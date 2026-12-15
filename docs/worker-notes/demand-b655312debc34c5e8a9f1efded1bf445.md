Plan: generic package Ricemath_Conjunction.Gauss2 in ada/src (principal_2d, mahalanobis_2d, pc_small_radius) with AUnit fixture replay and ports of the two Rust tests.
Part 2 has no hypot/atan2/exp libm ports; local helpers use Ada elementary functions. Bit-exact libm ports remain for a later row.
Wrote Gauss2 package and AUnit test; builds clean with tests.gpr. Could not run test_main: the sandbox asks approval for the binary.
