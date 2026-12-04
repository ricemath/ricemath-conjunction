function result = encounter_duration(varargin)
% ENCOUNTER_DURATION encounter duration in t.
%   result = ricemath.conjunction.encounter_duration(miss, speed, d)
%   miss: real array; packed leading rows [miss].
%   speed: real array; packed leading rows [speed].
%   d: real array; packed leading rows [d].
%   Units: lengths L, times t, velocity L/t, covariance L^2; angles radians.
%   Output: real array or struct with C field names; single inputs give single.
%   Errors: ricemath:conjunction:<C kind name>; incompatible shapes are invalid_input.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_conjunction_call('encounter_duration', [1, 1, 1], varargin{:});
end
