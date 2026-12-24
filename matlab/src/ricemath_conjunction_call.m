function [result, err] = ricemath_conjunction_call(name, counts, varargin)
    % RICEMATH_CONJUNCTION_CALL Broadcast real arrays and invoke the MEX gateway.
    % Packed inputs have components in the leading dimension, then batch dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    if numel(varargin) ~= numel(counts)
        error('ricemath:conjunction:invalid_input', 'Wrong number of arguments');
    end
    if strcmp(name, 'pc_monte_carlo')
        [result, err] = monte_carlo_call(varargin{:});
        err = check_error(err, nargout);
        return
    end
    parts = {};
    for index = 1:numel(counts)
        value = varargin{index};
        if ~is_real_array(value)
            if isstruct(value) || iscell(value)
                [result, err] = measured_call(name, counts, varargin);
                err = check_error(err, nargout);
                return
            end
            error('ricemath:conjunction:invalid_input', 'Expected full real floating arrays');
        end
        if counts(index) == 1
            parts{end + 1} = value;
        else
            if size(value, 1) ~= counts(index)
                error('ricemath:conjunction:invalid_input', 'Wrong packed component count');
            end
            shape = size(value);
            shape = [shape(2:end), 1];
            value = reshape(value, counts(index), []);
            for component = 1:counts(index)
                parts{end + 1} = reshape(value(component, :), shape);
            end
        end
    end
    precision = floating_precision(parts);
    if all(cellfun(@isscalar, parts))
        parts = cellfun(@(value) cast(value, precision), parts, 'UniformOutput', false);
    else
        shape = zeros(size(parts{1}), precision);
        try
            for index = 2:numel(parts)
                shape = bsxfun(@plus, shape, zeros(size(parts{index}), precision));
            end
            for index = 1:numel(parts)
                parts{index} = bsxfun(@times, cast(parts{index}, precision), ...
                                      ones(size(shape), precision));
            end
        catch fault
            error('ricemath:conjunction:invalid_input', '%s', fault.message);
        end
    end
    [result, err] = ricemath_conjunction_mex(name, parts{:});
    err = check_error(err, nargout);
end

function err = check_error(err, outputs)
    % CHECK_ERROR Describe C failures and throw only for the one-output form.
    if ~isempty(err)
        if strcmp(err.kind_name, 'invalid_input')
            err.message = sprintf('invalid input %s: %s', err.field, err.reason);
        else
            err.message = sprintf('%s: %s', strrep(err.kind_name, '_', ' '), err.reason);
        end
        if outputs < 2
            error(['ricemath:conjunction:' err.kind_name], '%s', err.message);
        end
    end
end

function [result, err] = monte_carlo_call(relative, covariance, radius, normals, alpha)
    % MONTE_CARLO_CALL Validate shapes and preserve caller draw order.
    parts = {relative, covariance, radius, normals, alpha};
    counts = [6, 36, 1, numel(normals), 1];
    precision = floating_precision(parts);
    for index = 1:numel(parts)
        value = parts{index};
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || ...
           issparse(value) || numel(value) ~= counts(index)
            error('ricemath:conjunction:invalid_input', 'Wrong Monte Carlo input shape');
        end
        parts{index} = cast(value(:), precision);
    end
    [result, err] = ricemath_conjunction_mex('pc_monte_carlo', parts{:});
end

function precision = floating_precision(parts)
    % FLOATING_PRECISION Select single precision when any input uses single.
    precision = 'double';
    if any(cellfun(@(value) isa(value, 'single'), parts))
        precision = 'single';
    end
end

function [result, err] = measured_call(name, counts, args)
    % MEASURED_CALL Evaluate scalar inputs with value and std_dev through the C propagation.
    values = zeros(1, sum(counts));
    devs = zeros(1, sum(counts));
    narrow = false;
    at = 0;
    for index = 1:numel(counts)
        [value, dev, single_input] = split_argument(args{index}, counts(index));
        values(at + (1:counts(index))) = value;
        devs(at + (1:counts(index))) = dev;
        narrow = narrow || single_input;
        at = at + counts(index);
    end
    [raw, err] = ricemath_conjunction_mex('propagate', name, values, devs, double(narrow));
    if ~isempty(err)
        result = [];
        return
    end
    result = measured_result(name, raw, narrow);
end

function [value, dev, narrow] = split_argument(arg, count)
    % SPLIT_ARGUMENT Read one number, scalar struct or cell of them as values and deviations.
    narrow = false;
    if isstruct(arg)
        if numel(arg) ~= 1
            error('ricemath:conjunction:invalid_input', 'Struct arrays are not accepted');
        end
        if ~isfield(arg, 'value') || ~isfield(arg, 'std_dev')
            error('ricemath:conjunction:invalid_input', ...
                  'A measured input needs the fields value and std_dev');
        end
        [value, narrow] = real_row(arg.value, count, 'value');
        [dev, narrow_dev] = real_row(arg.std_dev, count, 'std_dev');
        narrow = narrow || narrow_dev;
    elseif iscell(arg) && count > 1 && numel(arg) == count
        value = zeros(1, count);
        dev = zeros(1, count);
        for item = 1:count
            [value(item), dev(item), narrow_item] = split_argument(arg{item}, 1);
            narrow = narrow || narrow_item;
        end
    else
        [value, narrow] = real_row(arg, count, 'value');
        dev = zeros(1, count);
    end
end

function [row, narrow] = real_row(x, count, label)
    % REAL_ROW Check a full real floating array of the expected size and return a double row.
    if ~(isa(x, 'double') || isa(x, 'single')) || ~isreal(x) || issparse(x) || numel(x) ~= count
        error('ricemath:conjunction:invalid_input', ...
              'Measured calls take full real scalars or packed vectors (%s)', label);
    end
    narrow = isa(x, 'single');
    row = double(x(:)).';
end

function result = measured_result(name, raw, narrow)
    % MEASURED_RESULT Build value, std_dev and gradient, warn near limits, mark lost outputs.
    labels = strsplit(raw.labels);
    fields = strsplit(raw.fields);
    precision = 'double';
    if narrow
        precision = 'single';
    end
    unavailable = struct();
    parts = struct('value', {{}}, 'std_dev', {{}}, 'gradient', {{}});
    for k = 1:numel(fields)
        kind = mod(raw.note(k), 256);
        input = '';
        position = floor(raw.note(k) / 256);
        if position > 0
            input = labels{position};
        end
        if kind == 2
            unavailable.(fields{k}) = 'unavailable: no single linear uncertainty';
            if ~isempty(raw.reason)
                unavailable.(fields{k}) = ['unavailable: ' raw.reason];
            elseif ~isempty(input)
                unavailable.(fields{k}) = ['unavailable: input ' input];
            end
        elseif kind == 1
            if isempty(input)
                input = 'unknown';
            end
            warning('ricemath:conjunction:near_limit', '%s: near_limit: input %s', name, input);
        end
        parts.value{k} = cast(raw.value(k), precision);
        parts.std_dev{k} = cast(raw.std_dev(k), precision);
        parts.gradient{k} = cast(raw.gradient(k, :), precision);
    end
    result = struct('value', pick(fields, parts.value), 'std_dev', pick(fields, parts.std_dev), ...
                    'gradient', pick(fields, parts.gradient), 'inputs', {labels}, ...
                    'unavailable', unavailable);
end

function out = pick(fields, items)
    % PICK Return the one output as is, or a struct with the C output names.
    if numel(fields) == 1 && strcmp(fields{1}, 'value')
        out = items{1};
    else
        out = cell2struct(items(:), fields(:), 1);
    end
end

function ok = is_real_array(value)
    % IS_REAL_ARRAY True for a full real double or single array.
    ok = (isa(value, 'double') || isa(value, 'single')) && isreal(value) && ~issparse(value);
end
