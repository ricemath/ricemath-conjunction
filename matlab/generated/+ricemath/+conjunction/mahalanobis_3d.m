function varargout = mahalanobis_3d(varargin)
% MAHALANOBIS_3D distance in standard deviations between two states with covariances, dimensionless.
%   result = ricemath.conjunction.mahalanobis_3d(r1, r2, c1, c2)
%   r1: real array; packed leading rows [x, y, z].
%   r2: real array; packed leading rows [x, y, z].
%   c1: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   c2: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('mahalanobis_3d', [3, 3, 6, 6], varargin{:});
end
