function result = cov_inertial_to_rtn(varargin)
% COV_INERTIAL_TO_RTN RTN covariance in L^2.
%   result = ricemath.conjunction.cov_inertial_to_rtn(s, c)
%   s: real array; packed leading rows [r[3], v[3]].
%   c: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('cov_inertial_to_rtn', [6, 6], varargin{:});
end
