function varargout = mahalanobis_3d_tail(varargin)
% MAHALANOBIS_3D_TAIL chance that a three-dimensional normal error is at least d standard deviations long, dimensionless.
%   result = ricemath.conjunction.mahalanobis_3d_tail(d)
%   d: real array; packed leading rows [d].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('mahalanobis_3d_tail', [1], varargin{:});
end
