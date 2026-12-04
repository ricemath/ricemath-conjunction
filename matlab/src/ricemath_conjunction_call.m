function result = ricemath_conjunction_call(name, counts, varargin)
    % RICEMATH_CONJUNCTION_CALL Broadcast real arrays and invoke the MEX gateway.
    % Packed inputs have components in the leading dimension, then batch dimensions.
    % Copyright (c) 2026 Kevin J. Rice
    if numel(varargin) ~= numel(counts)
        error('ricemath:conjunction:invalid_input', 'Wrong number of arguments');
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
    precision = 'double';
    if any(cellfun(@(value) isa(value, 'single'), parts))
        precision = 'single';
    end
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
    result = ricemath_conjunction_mex(name, parts{:});
end
