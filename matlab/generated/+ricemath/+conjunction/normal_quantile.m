function result = normal_quantile(varargin)
% NORMAL_QUANTILE normal quantile, dimensionless.
%   result = ricemath.conjunction.normal_quantile(p)
%   p: real array; packed leading rows [p].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('normal_quantile', [1], varargin{:});
end
