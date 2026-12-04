% EXAMPLE Conjunction calls with km, seconds, and covariance in km squared.
% Copyright (c) 2026 Kevin J. Rice
s1 = [7000; 0; 0; 0; 7.5; 0];
s2 = [7000.2; 0.5; 0.1; 0; -7.4; 0.3];
approach = ricemath.conjunction.closest_approach(s1, s2);
fprintf('closest_approach: %.12g %.12g %.12g\n', ...
        approach.t, approach.miss, approach.speed);
e = [1; 0; 2; 0; 2];
pc = ricemath.conjunction.pc_foster(e, 0.5);
fprintf('pc_foster: %.12g\n', pc);
maximum = ricemath.conjunction.pc_max_small_radius(e, 0.5);
fprintf('pc_max_small_radius: %.12g %.12g\n', maximum.pc, maximum.k);
mass = ricemath.conjunction.normal_centred(single(0), single(1));
fprintf('normal_centred single: %.12g\n', mass);
gap = ricemath.conjunction.apsis_gap(7000, 0.01, 8000, 0.02);
fprintf('apsis_gap: %.12g\n', gap);
[result, err] = ricemath.conjunction.pc_foster(e, 0);
assert(isempty(result));
fprintf('error: %.12g %s %s\n', err.status, err.kind_name, err.field);
