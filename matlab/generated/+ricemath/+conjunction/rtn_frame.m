function result = rtn_frame(varargin)
% RTN_FRAME dimensionless RTN axes.
%   result = ricemath.conjunction.rtn_frame(s)
%   s: real array; packed leading rows [r[3], v[3]].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('rtn_frame', [6], varargin{:});
end
