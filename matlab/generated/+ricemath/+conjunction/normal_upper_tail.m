function result = normal_upper_tail(varargin)
% NORMAL_UPPER_TAIL normal upper tail probability, dimensionless.
%   result = ricemath.conjunction.normal_upper_tail(x)
%   x: real array; packed leading rows [x].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('normal_upper_tail', [1], varargin{:});
end
