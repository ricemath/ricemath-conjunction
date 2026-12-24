function varargout = principal_2d(varargin)
% PRINCIPAL_2D principal variances in L^2 and angle in radians.
%   result = ricemath.conjunction.principal_2d(sxx, sxy, syy)
%   sxx: real array; packed leading rows [sxx].
%   sxy: real array; packed leading rows [sxy].
%   syy: real array; packed leading rows [syy].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('principal_2d', [1, 1, 1], varargin{:});
end
