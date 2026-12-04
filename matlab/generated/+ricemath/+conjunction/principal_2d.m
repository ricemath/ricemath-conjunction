function result = principal_2d(varargin)
% PRINCIPAL_2D principal variances in L^2 and angle in radians.
%   result = ricemath.conjunction.principal_2d(sxx, sxy, syy)
%   sxx: real array; packed leading rows [sxx].
%   sxy: real array; packed leading rows [sxy].
%   syy: real array; packed leading rows [syy].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('principal_2d', [1, 1, 1], varargin{:});
end
