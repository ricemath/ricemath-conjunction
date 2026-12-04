function result = pc_max_orientation_scale(varargin)
% PC_MAX_ORIENTATION_SCALE maximum probability and scale over orientation, dimensionless.
%   result = ricemath.conjunction.pc_max_orientation_scale(e, r)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   r: real array; packed leading rows [r].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('pc_max_orientation_scale', [5, 1], varargin{:});
end
