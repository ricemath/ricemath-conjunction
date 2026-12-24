function varargout = normal_interval(varargin)
% NORMAL_INTERVAL normal probability of an interval, dimensionless.
%   result = ricemath.conjunction.normal_interval(lo, hi)
%   lo: real array; packed leading rows [lo].
%   hi: real array; packed leading rows [hi].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('normal_interval', [1, 1], varargin{:});
end
