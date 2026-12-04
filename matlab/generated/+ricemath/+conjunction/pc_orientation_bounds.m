function result = pc_orientation_bounds(varargin)
% PC_ORIENTATION_BOUNDS smallest and largest probability over rotations, dimensionless.
%   result = ricemath.conjunction.pc_orientation_bounds(e, r)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   r: real array; packed leading rows [r].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('pc_orientation_bounds', [5, 1], varargin{:});
end
