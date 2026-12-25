function varargout = miss_vector_rtn(varargin)
% MISS_VECTOR_RTN miss vector on RTN axes in L.
%   result = ricemath.conjunction.miss_vector_rtn(s1, s2)
%   s1: real array; packed leading rows [r[3], v[3]].
%   s2: real array; packed leading rows [r[3], v[3]].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   [result, err] returns C failures as details, or err = [] on success.
%   Errors: ricemath:conjunction:<C kind name>; bad shapes are invalid_input.
%   Measured: a scalar struct with fields value and std_dev may replace any
%   number; the result is a struct with value, std_dev and gradient.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:max(1, nargout)}] = ricemath_conjunction_call('miss_vector_rtn', [6, 6], varargin{:});
end
