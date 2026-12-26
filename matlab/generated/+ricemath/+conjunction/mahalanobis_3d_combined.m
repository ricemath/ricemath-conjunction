function varargout = mahalanobis_3d_combined(varargin)
% MAHALANOBIS_3D_COMBINED distance in standard deviations for one miss vector and one combined covariance, dimensionless.
%   result = ricemath.conjunction.mahalanobis_3d_combined(r, c)
%   r: real array; packed leading rows [x, y, z].
%   c: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('mahalanobis_3d_combined', [3, 6], varargin{:});
end
