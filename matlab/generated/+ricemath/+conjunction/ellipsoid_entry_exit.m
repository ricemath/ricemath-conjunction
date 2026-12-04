function result = ellipsoid_entry_exit(varargin)
% ELLIPSOID_ENTRY_EXIT entry and exit times in t.
%   result = ricemath.conjunction.ellipsoid_entry_exit(dr, dv, axes)
%   dr: real array; packed leading rows [x, y, z].
%   dv: real array; packed leading rows [x, y, z].
%   axes: real array; packed leading rows [x, y, z].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('ellipsoid_entry_exit', [3, 3, 3], varargin{:});
end
