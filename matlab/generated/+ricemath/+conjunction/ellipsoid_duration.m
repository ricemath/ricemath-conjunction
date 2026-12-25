function varargout = ellipsoid_duration(varargin)
% ELLIPSOID_DURATION duration inside the ellipsoid in t.
%   result = ricemath.conjunction.ellipsoid_duration(dr, dv, axes)
%   dr: real array; packed leading rows [x, y, z].
%   dv: real array; packed leading rows [x, y, z].
%   axes: real array; packed leading rows [x, y, z].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('ellipsoid_duration', [3, 3, 3], varargin{:});
end
