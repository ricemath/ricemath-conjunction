function result = mahalanobis_2d(varargin)
% MAHALANOBIS_2D squared Mahalanobis distance, dimensionless.
%   result = ricemath.conjunction.mahalanobis_2d(e)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('mahalanobis_2d', [5], varargin{:});
end
