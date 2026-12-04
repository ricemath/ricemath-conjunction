function result = miss_vector_rtn(varargin)
% MISS_VECTOR_RTN miss vector on RTN axes in L.
%   result = ricemath.conjunction.miss_vector_rtn(s1, s2)
%   s1: real array; packed leading rows [r[3], v[3]].
%   s2: real array; packed leading rows [r[3], v[3]].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('miss_vector_rtn', [6, 6], varargin{:});
end
