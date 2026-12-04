function result = relative_state_rtn(varargin)
% RELATIVE_STATE_RTN relative state on RTN axes in L and L/t.
%   result = ricemath.conjunction.relative_state_rtn(s1, s2)
%   s1: real array; packed leading rows [r[3], v[3]].
%   s2: real array; packed leading rows [r[3], v[3]].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('relative_state_rtn', [6, 6], varargin{:});
end
