function result = apsis_gap(varargin)
% APSIS_GAP apsis gap in L.
%   result = ricemath.conjunction.apsis_gap(a1, e1, a2, e2)
%   a1: real array; packed leading rows [a1].
%   e1: real array; packed leading rows [e1].
%   a2: real array; packed leading rows [a2].
%   e2: real array; packed leading rows [e2].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('apsis_gap', [1, 1, 1, 1], varargin{:});
end
