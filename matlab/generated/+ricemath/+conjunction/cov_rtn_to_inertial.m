function result = cov_rtn_to_inertial(varargin)
% COV_RTN_TO_INERTIAL inertial covariance in L^2.
%   result = ricemath.conjunction.cov_rtn_to_inertial(s, c)
%   s: real array; packed leading rows [r[3], v[3]].
%   c: real array; packed leading rows [xx, xy, xz, yy, yz, zz].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('cov_rtn_to_inertial', [6, 6], varargin{:});
end
