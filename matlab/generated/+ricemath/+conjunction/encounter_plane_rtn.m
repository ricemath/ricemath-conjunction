function varargout = encounter_plane_rtn(varargin)
% ENCOUNTER_PLANE_RTN encounter plane offsets and covariance from RTN covariances in L and L^2.
%   result = ricemath.conjunction.encounter_plane_rtn(s1, s2, c1_rtn, c2_rtn)
%   s1: real array; packed leading rows [r[3], v[3]].
%   s2: real array; packed leading rows [r[3], v[3]].
%   c1_rtn: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   c2_rtn: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('encounter_plane_rtn', [6, 6, 6, 6], varargin{:});
end
