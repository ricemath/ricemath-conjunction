function result = normal_centred(varargin)
% NORMAL_CENTRED normal probability of a centred interval, dimensionless.
%   result = ricemath.conjunction.normal_centred(centre, half)
%   centre: real array; packed leading rows [centre].
%   half: real array; packed leading rows [half].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('normal_centred', [1, 1], varargin{:});
end
