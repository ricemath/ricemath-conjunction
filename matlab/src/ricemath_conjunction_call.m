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
        if ~(isa(value, 'double') || isa(value, 'single')) || ~isreal(value) || issparse(value)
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
