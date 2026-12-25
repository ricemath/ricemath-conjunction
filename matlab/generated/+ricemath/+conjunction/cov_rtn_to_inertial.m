function varargout = cov_rtn_to_inertial(varargin)
% COV_RTN_TO_INERTIAL inertial covariance in L^2.
%   result = ricemath.conjunction.cov_rtn_to_inertial(s, c)
%   s: real array; packed leading rows [r[3], v[3]].
%   c: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('cov_rtn_to_inertial', [6, 6], varargin{:});
end
