function result = pc_max_major_axis(varargin)
% PC_MAX_MAJOR_AXIS maximum probability and scale with the major axis, dimensionless.
%   result = ricemath.conjunction.pc_max_major_axis(e, r)
%   e: real array; packed leading rows [xm, zm, sxx, sxz, szz].
%   r: real array; packed leading rows [r].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('pc_max_major_axis', [5, 1], varargin{:});
end
