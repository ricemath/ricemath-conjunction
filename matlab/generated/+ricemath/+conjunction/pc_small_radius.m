function result = pc_small_radius(varargin)
% PC_SMALL_RADIUS small-radius probability, dimensionless.
%   result = ricemath.conjunction.pc_small_radius(e, r)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   r: real array; packed leading rows [r].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('pc_small_radius', [5, 1], varargin{:});
end
