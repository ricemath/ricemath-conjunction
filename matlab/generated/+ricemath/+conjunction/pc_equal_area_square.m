function varargout = pc_equal_area_square(varargin)
% PC_EQUAL_AREA_SQUARE equal-area square collision probability, dimensionless.
%   result = ricemath.conjunction.pc_equal_area_square(e, r)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   r: real array; packed leading rows [r].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('pc_equal_area_square', [5, 1], varargin{:});
end
