function varargout = pc_dilution_scales(varargin)
% PC_DILUTION_SCALES dilution scales at a probability threshold, dimensionless.
%   result = ricemath.conjunction.pc_dilution_scales(e, r, threshold)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   r: real array; packed leading rows [r].
%   threshold: real array; packed leading rows [threshold].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('pc_dilution_scales', [5, 1, 1], varargin{:});
end
