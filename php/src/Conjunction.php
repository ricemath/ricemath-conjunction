<?php

// DO NOT EDIT. Made by python3 -I tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\Conjunction;

/** One static method for each function of the C library. */
final class Conjunction
{
    /** Time, length and speed. */
    public static function closestApproach(State $s1, State $s2): Approach
    {
        return Marshal::call('rm_conjunction_closest_approach', false, [$s1, $s2], Approach::class);
    }

    /** Time, length and speed. */
    public static function closestApproachF32(State $s1, State $s2): Approach
    {
        return Marshal::call('rm_conjunction_closest_approach_f32', true, [$s1, $s2], Approach::class);
    }

    /** Dimensionless encounter axes. */
    public static function encounterFrame(State $s1, State $s2): Frame
    {
        return Marshal::call('rm_conjunction_encounter_frame', false, [$s1, $s2], Frame::class);
    }

    /** Dimensionless encounter axes. */
    public static function encounterFrameF32(State $s1, State $s2): Frame
    {
        return Marshal::call('rm_conjunction_encounter_frame_f32', true, [$s1, $s2], Frame::class);
    }

    /** Dimensionless RTN axes. */
    public static function rtnFrame(State $s): Frame
    {
        return Marshal::call('rm_conjunction_rtn_frame', false, [$s], Frame::class);
    }

    /** Dimensionless RTN axes. */
    public static function rtnFrameF32(State $s): Frame
    {
        return Marshal::call('rm_conjunction_rtn_frame_f32', true, [$s], Frame::class);
    }

    /** Inertial covariance in L^2. */
    public static function covRtnToInertial(State $s, Cov3 $c): Cov3
    {
        return Marshal::call('rm_conjunction_cov_rtn_to_inertial', false, [$s, $c], Cov3::class);
    }

    /** Inertial covariance in L^2. */
    public static function covRtnToInertialF32(State $s, Cov3 $c): Cov3
    {
        return Marshal::call('rm_conjunction_cov_rtn_to_inertial_f32', true, [$s, $c], Cov3::class);
    }

    /** RTN covariance in L^2. */
    public static function covInertialToRtn(State $s, Cov3 $c): Cov3
    {
        return Marshal::call('rm_conjunction_cov_inertial_to_rtn', false, [$s, $c], Cov3::class);
    }

    /** RTN covariance in L^2. */
    public static function covInertialToRtnF32(State $s, Cov3 $c): Cov3
    {
        return Marshal::call('rm_conjunction_cov_inertial_to_rtn_f32', true, [$s, $c], Cov3::class);
    }

    /** Encounter plane offsets and covariance in L and L^2. */
    public static function encounterPlane(State $s1, State $s2, Cov3 $c1, Cov3 $c2): Encounter
    {
        return Marshal::call('rm_conjunction_encounter_plane', false, [$s1, $s2, $c1, $c2], Encounter::class);
    }

    /** Encounter plane offsets and covariance in L and L^2. */
    public static function encounterPlaneF32(State $s1, State $s2, Cov3 $c1, Cov3 $c2): Encounter
    {
        return Marshal::call('rm_conjunction_encounter_plane_f32', true, [$s1, $s2, $c1, $c2], Encounter::class);
    }

    /** Principal variances in L^2 and angle in radians. */
    public static function principal2d(float $sxx, float $sxy, float $syy): Principal2
    {
        return Marshal::call('rm_conjunction_principal_2d', false, [$sxx, $sxy, $syy], Principal2::class);
    }

    /** Principal variances in L^2 and angle in radians. */
    public static function principal2dF32(float $sxx, float $sxy, float $syy): Principal2
    {
        return Marshal::call('rm_conjunction_principal_2d_f32', true, [$sxx, $sxy, $syy], Principal2::class);
    }

    /** Squared Mahalanobis distance, dimensionless. */
    public static function mahalanobis2d(Encounter $e): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_2d', false, [$e], 'float');
    }

    /** Squared Mahalanobis distance, dimensionless. */
    public static function mahalanobis2dF32(Encounter $e): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_2d_f32', true, [$e], 'float');
    }

    /** Small-radius probability, dimensionless. */
    public static function pcSmallRadius(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_small_radius', false, [$e, $r], 'float');
    }

    /** Small-radius probability, dimensionless. */
    public static function pcSmallRadiusF32(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_small_radius_f32', true, [$e, $r], 'float');
    }

    /** Normal probability of an interval, dimensionless. */
    public static function normalInterval(float $lo, float $hi): float
    {
        return Marshal::call('rm_conjunction_normal_interval', false, [$lo, $hi], 'float');
    }

    /** Normal probability of an interval, dimensionless. */
    public static function normalIntervalF32(float $lo, float $hi): float
    {
        return Marshal::call('rm_conjunction_normal_interval_f32', true, [$lo, $hi], 'float');
    }

    /** Normal probability of a centred interval, dimensionless. */
    public static function normalCentred(float $centre, float $half): float
    {
        return Marshal::call('rm_conjunction_normal_centred', false, [$centre, $half], 'float');
    }

    /** Normal probability of a centred interval, dimensionless. */
    public static function normalCentredF32(float $centre, float $half): float
    {
        return Marshal::call('rm_conjunction_normal_centred_f32', true, [$centre, $half], 'float');
    }

    /** Foster collision probability, dimensionless. */
    public static function pcFoster(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_foster', false, [$e, $r], 'float');
    }

    /** Foster collision probability, dimensionless. */
    public static function pcFosterF32(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_foster_f32', true, [$e, $r], 'float');
    }

    /** Chan collision probability, dimensionless. */
    public static function pcChan(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_chan', false, [$e, $r], 'float');
    }

    /** Chan collision probability, dimensionless. */
    public static function pcChanF32(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_chan_f32', true, [$e, $r], 'float');
    }

    /** Equal-area square collision probability, dimensionless. */
    public static function pcEqualAreaSquare(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_equal_area_square', false, [$e, $r], 'float');
    }

    /** Equal-area square collision probability, dimensionless. */
    public static function pcEqualAreaSquareF32(Encounter $e, float $r): float
    {
        return Marshal::call('rm_conjunction_pc_equal_area_square_f32', true, [$e, $r], 'float');
    }

    /** Maximum probability and scale, dimensionless. */
    public static function pcMaxSmallRadius(Encounter $e, float $r): PcMax
    {
        return Marshal::call('rm_conjunction_pc_max_small_radius', false, [$e, $r], PcMax::class);
    }

    /** Maximum probability and scale, dimensionless. */
    public static function pcMaxSmallRadiusF32(Encounter $e, float $r): PcMax
    {
        return Marshal::call('rm_conjunction_pc_max_small_radius_f32', true, [$e, $r], PcMax::class);
    }

    /** Apsis gap in L. */
    public static function apsisGap(float $a1, float $e1, float $a2, float $e2): float
    {
        return Marshal::call('rm_conjunction_apsis_gap', false, [$a1, $e1, $a2, $e2], 'float');
    }

    /** Apsis gap in L. */
    public static function apsisGapF32(float $a1, float $e1, float $a2, float $e2): float
    {
        return Marshal::call('rm_conjunction_apsis_gap_f32', true, [$a1, $e1, $a2, $e2], 'float');
    }

    /** Encounter duration in t. */
    public static function encounterDuration(float $miss, float $speed, float $d): float
    {
        return Marshal::call('rm_conjunction_encounter_duration', false, [$miss, $speed, $d], 'float');
    }

    /** Encounter duration in t. */
    public static function encounterDurationF32(float $miss, float $speed, float $d): float
    {
        return Marshal::call('rm_conjunction_encounter_duration_f32', true, [$miss, $speed, $d], 'float');
    }

    /** Smallest and largest probability over rotations, dimensionless. */
    public static function pcOrientationBounds(Encounter $e, float $r): Pair
    {
        return Marshal::call('rm_conjunction_pc_orientation_bounds', false, [$e, $r], Pair::class);
    }

    /** Smallest and largest probability over rotations, dimensionless. */
    public static function pcOrientationBoundsF32(Encounter $e, float $r): Pair
    {
        return Marshal::call('rm_conjunction_pc_orientation_bounds_f32', true, [$e, $r], Pair::class);
    }

    /** Maximum probability and scale with the major axis, dimensionless. */
    public static function pcMaxMajorAxis(Encounter $e, float $r): PcMax
    {
        return Marshal::call('rm_conjunction_pc_max_major_axis', false, [$e, $r], PcMax::class);
    }

    /** Maximum probability and scale with the major axis, dimensionless. */
    public static function pcMaxMajorAxisF32(Encounter $e, float $r): PcMax
    {
        return Marshal::call('rm_conjunction_pc_max_major_axis_f32', true, [$e, $r], PcMax::class);
    }

    /** Maximum probability and scale over orientation, dimensionless. */
    public static function pcMaxOrientationScale(Encounter $e, float $r): PcMax
    {
        return Marshal::call('rm_conjunction_pc_max_orientation_scale', false, [$e, $r], PcMax::class);
    }

    /** Maximum probability and scale over orientation, dimensionless. */
    public static function pcMaxOrientationScaleF32(Encounter $e, float $r): PcMax
    {
        return Marshal::call('rm_conjunction_pc_max_orientation_scale_f32', true, [$e, $r], PcMax::class);
    }

    /** Scaled small-radius probability, dimensionless. */
    public static function pcSmallRadiusScaled(Encounter $e, float $r, float $k): float
    {
        return Marshal::call('rm_conjunction_pc_small_radius_scaled', false, [$e, $r, $k], 'float');
    }

    /** Scaled small-radius probability, dimensionless. */
    public static function pcSmallRadiusScaledF32(Encounter $e, float $r, float $k): float
    {
        return Marshal::call('rm_conjunction_pc_small_radius_scaled_f32', true, [$e, $r, $k], 'float');
    }

    /** Dilution scales at a probability threshold, dimensionless. */
    public static function pcDilutionScales(Encounter $e, float $r, float $threshold): Pair
    {
        return Marshal::call('rm_conjunction_pc_dilution_scales', false, [$e, $r, $threshold], Pair::class);
    }

    /** Dilution scales at a probability threshold, dimensionless. */
    public static function pcDilutionScalesF32(Encounter $e, float $r, float $threshold): Pair
    {
        return Marshal::call('rm_conjunction_pc_dilution_scales_f32', true, [$e, $r, $threshold], Pair::class);
    }

    /** Normal upper tail probability, dimensionless. */
    public static function normalUpperTail(float $x): float
    {
        return Marshal::call('rm_conjunction_normal_upper_tail', false, [$x], 'float');
    }

    /** Normal upper tail probability, dimensionless. */
    public static function normalUpperTailF32(float $x): float
    {
        return Marshal::call('rm_conjunction_normal_upper_tail_f32', true, [$x], 'float');
    }

    /** Normal upper quantile, dimensionless. */
    public static function normalUpperQuantile(float $q): float
    {
        return Marshal::call('rm_conjunction_normal_upper_quantile', false, [$q], 'float');
    }

    /** Normal upper quantile, dimensionless. */
    public static function normalUpperQuantileF32(float $q): float
    {
        return Marshal::call('rm_conjunction_normal_upper_quantile_f32', true, [$q], 'float');
    }

    /** Normal quantile, dimensionless. */
    public static function normalQuantile(float $p): float
    {
        return Marshal::call('rm_conjunction_normal_quantile', false, [$p], 'float');
    }

    /** Normal quantile, dimensionless. */
    public static function normalQuantileF32(float $p): float
    {
        return Marshal::call('rm_conjunction_normal_quantile_f32', true, [$p], 'float');
    }

    /** Entry and exit times in t. */
    public static function ellipsoidEntryExit(Vec3 $dr, Vec3 $dv, Vec3 $axes): Pair
    {
        return Marshal::call('rm_conjunction_ellipsoid_entry_exit', false, [$dr, $dv, $axes], Pair::class);
    }

    /** Entry and exit times in t. */
    public static function ellipsoidEntryExitF32(Vec3 $dr, Vec3 $dv, Vec3 $axes): Pair
    {
        return Marshal::call('rm_conjunction_ellipsoid_entry_exit_f32', true, [$dr, $dv, $axes], Pair::class);
    }

    /** Duration inside the ellipsoid in t. */
    public static function ellipsoidDuration(Vec3 $dr, Vec3 $dv, Vec3 $axes): float
    {
        return Marshal::call('rm_conjunction_ellipsoid_duration', false, [$dr, $dv, $axes], 'float');
    }

    /** Duration inside the ellipsoid in t. */
    public static function ellipsoidDurationF32(Vec3 $dr, Vec3 $dv, Vec3 $axes): float
    {
        return Marshal::call('rm_conjunction_ellipsoid_duration_f32', true, [$dr, $dv, $axes], 'float');
    }

    /** Encounter plane offsets and covariance from RTN covariances in L and L^2. */
    public static function encounterPlaneRtn(State $s1, State $s2, Cov3 $c1_rtn, Cov3 $c2_rtn): Encounter
    {
        return Marshal::call('rm_conjunction_encounter_plane_rtn', false, [$s1, $s2, $c1_rtn, $c2_rtn], Encounter::class);
    }

    /** Encounter plane offsets and covariance from RTN covariances in L and L^2. */
    public static function encounterPlaneRtnF32(State $s1, State $s2, Cov3 $c1_rtn, Cov3 $c2_rtn): Encounter
    {
        return Marshal::call('rm_conjunction_encounter_plane_rtn_f32', true, [$s1, $s2, $c1_rtn, $c2_rtn], Encounter::class);
    }

    /** Relative state on RTN axes in L and L/t. */
    public static function relativeStateRtn(State $s1, State $s2): State
    {
        return Marshal::call('rm_conjunction_relative_state_rtn', false, [$s1, $s2], State::class);
    }

    /** Relative state on RTN axes in L and L/t. */
    public static function relativeStateRtnF32(State $s1, State $s2): State
    {
        return Marshal::call('rm_conjunction_relative_state_rtn_f32', true, [$s1, $s2], State::class);
    }

    /** Miss vector on RTN axes in L. */
    public static function missVectorRtn(State $s1, State $s2): Vec3
    {
        return Marshal::call('rm_conjunction_miss_vector_rtn', false, [$s1, $s2], Vec3::class);
    }

    /** Miss vector on RTN axes in L. */
    public static function missVectorRtnF32(State $s1, State $s2): Vec3
    {
        return Marshal::call('rm_conjunction_miss_vector_rtn_f32', true, [$s1, $s2], Vec3::class);
    }

    /** Distance in standard deviations between two states with covariances, dimensionless. */
    public static function mahalanobis3d(Vec3 $r1, Vec3 $r2, Cov3 $c1, Cov3 $c2): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_3d', false, [$r1, $r2, $c1, $c2], 'float');
    }

    /** Distance in standard deviations between two states with covariances, dimensionless. */
    public static function mahalanobis3dF32(Vec3 $r1, Vec3 $r2, Cov3 $c1, Cov3 $c2): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_3d_f32', true, [$r1, $r2, $c1, $c2], 'float');
    }

    /** Distance in standard deviations for one miss vector and one combined covariance, dimensionless. */
    public static function mahalanobis3dCombined(Vec3 $r, Cov3 $c): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_3d_combined', false, [$r, $c], 'float');
    }

    /** Distance in standard deviations for one miss vector and one combined covariance, dimensionless. */
    public static function mahalanobis3dCombinedF32(Vec3 $r, Cov3 $c): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_3d_combined_f32', true, [$r, $c], 'float');
    }

    /** Chance that a three-dimensional normal error is at least d standard deviations long, dimensionless. */
    public static function mahalanobis3dTail(float $d): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_3d_tail', false, [$d], 'float');
    }

    /** Chance that a three-dimensional normal error is at least d standard deviations long, dimensionless. */
    public static function mahalanobis3dTailF32(float $d): float
    {
        return Marshal::call('rm_conjunction_mahalanobis_3d_tail_f32', true, [$d], 'float');
    }

    /** Return error kind. */
    public static function errorKind(int $code): int
    {
        return Loader::ffi()->rm_conjunction_error_kind($code);
    }

    /** Return error kind name. */
    public static function errorKindName(int $code): string
    {
        return Loader::ffi()->rm_conjunction_error_kind_name($code);
    }

    /** Return version. */
    public static function version(): string
    {
        return Loader::ffi()->rm_conjunction_version();
    }

    /** pcMonteCarlo */
    public static function pcMonteCarlo(State $relative, array $covariance, float $r, array $normals, float $alpha): MonteCarlo
    {
        return Marshal::call('rm_conjunction_pc_monte_carlo', false, [$relative, Marshal::exact($covariance, 36, 'covariance'), $r, $normals, count($normals), $alpha], MonteCarlo::class);
    }

    /** pcMonteCarloF32 */
    public static function pcMonteCarloF32(State $relative, array $covariance, float $r, array $normals, float $alpha): MonteCarlo
    {
        return Marshal::call('rm_conjunction_pc_monte_carlo_f32', true, [$relative, Marshal::exact($covariance, 36, 'covariance'), $r, $normals, count($normals), $alpha], MonteCarlo::class);
    }

    /** Return note text. */
    public static function noteText(int $note): string
    {
        return Loader::ffi()->rm_conjunction_note_text($note);
    }

    /** Pc of Foster with a standard deviation. */
    public static function pcFosterPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_foster_propagate', false, $value, $stdDev, $correlation, 6, 1);
    }

    /** Pc of Foster with a standard deviation. */
    public static function pcFosterPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_foster_propagate_f32', true, $value, $stdDev, $correlation, 6, 1);
    }

    /** Pc of Chan with a standard deviation. */
    public static function pcChanPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_chan_propagate', false, $value, $stdDev, $correlation, 6, 1);
    }

    /** Pc of Chan with a standard deviation. */
    public static function pcChanPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_chan_propagate_f32', true, $value, $stdDev, $correlation, 6, 1);
    }

    /** Small-radius Pc with a standard deviation. */
    public static function pcSmallRadiusPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_small_radius_propagate', false, $value, $stdDev, $correlation, 6, 1);
    }

    /** Small-radius Pc with a standard deviation. */
    public static function pcSmallRadiusPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_small_radius_propagate_f32', true, $value, $stdDev, $correlation, 6, 1);
    }

    /** Principal form (major variance, minor variance, angle) with a standard deviation. */
    public static function principal2dPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_principal_2d_propagate', false, $value, $stdDev, $correlation, 3, 3);
    }

    /** Principal form (major variance, minor variance, angle) with a standard deviation. */
    public static function principal2dPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_principal_2d_propagate_f32', true, $value, $stdDev, $correlation, 3, 3);
    }

    /** Normal interval probability with a standard deviation. */
    public static function normalIntervalPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_interval_propagate', false, $value, $stdDev, $correlation, 2, 1);
    }

    /** Normal interval probability with a standard deviation. */
    public static function normalIntervalPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_interval_propagate_f32', true, $value, $stdDev, $correlation, 2, 1);
    }

    /** Normal centred interval probability with a standard deviation. */
    public static function normalCentredPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_centred_propagate', false, $value, $stdDev, $correlation, 2, 1);
    }

    /** Normal centred interval probability with a standard deviation. */
    public static function normalCentredPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_centred_propagate_f32', true, $value, $stdDev, $correlation, 2, 1);
    }

    /** Normal upper tail, input x. 1 inputs, 1 outputs. with a standard deviation. */
    public static function normalUpperTailPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_upper_tail_propagate', false, $value, $stdDev, $correlation, 1, 1);
    }

    /** Normal upper tail, input x. 1 inputs, 1 outputs. with a standard deviation. */
    public static function normalUpperTailPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_upper_tail_propagate_f32', true, $value, $stdDev, $correlation, 1, 1);
    }

    /** Normal upper quantile, input q. 1 inputs, 1 outputs. with a standard deviation. */
    public static function normalUpperQuantilePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_upper_quantile_propagate', false, $value, $stdDev, $correlation, 1, 1);
    }

    /** Normal upper quantile, input q. 1 inputs, 1 outputs. with a standard deviation. */
    public static function normalUpperQuantilePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_upper_quantile_propagate_f32', true, $value, $stdDev, $correlation, 1, 1);
    }

    /** Normal quantile, input p. 1 inputs, 1 outputs. with a standard deviation. */
    public static function normalQuantilePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_quantile_propagate', false, $value, $stdDev, $correlation, 1, 1);
    }

    /** Normal quantile, input p. 1 inputs, 1 outputs. with a standard deviation. */
    public static function normalQuantilePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_normal_quantile_propagate_f32', true, $value, $stdDev, $correlation, 1, 1);
    }

    /** Apsis gap with a standard deviation. */
    public static function apsisGapPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_apsis_gap_propagate', false, $value, $stdDev, $correlation, 4, 1);
    }

    /** Apsis gap with a standard deviation. */
    public static function apsisGapPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_apsis_gap_propagate_f32', true, $value, $stdDev, $correlation, 4, 1);
    }

    /** Encounter duration with a standard deviation. */
    public static function encounterDurationPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_duration_propagate', false, $value, $stdDev, $correlation, 3, 1);
    }

    /** Encounter duration with a standard deviation. */
    public static function encounterDurationPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_duration_propagate_f32', true, $value, $stdDev, $correlation, 3, 1);
    }

    /** Maximum Pc and scale (pc, k) with a standard deviation. */
    public static function pcMaxSmallRadiusPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_max_small_radius_propagate', false, $value, $stdDev, $correlation, 6, 2);
    }

    /** Maximum Pc and scale (pc, k) with a standard deviation. */
    public static function pcMaxSmallRadiusPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_max_small_radius_propagate_f32', true, $value, $stdDev, $correlation, 6, 2);
    }

    /** Maximum Pc and scale with the major axis (pc, k) with a standard deviation. */
    public static function pcMaxMajorAxisPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_max_major_axis_propagate', false, $value, $stdDev, $correlation, 6, 2);
    }

    /** Maximum Pc and scale with the major axis (pc, k) with a standard deviation. */
    public static function pcMaxMajorAxisPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_max_major_axis_propagate_f32', true, $value, $stdDev, $correlation, 6, 2);
    }

    /** Maximum Pc and scale over orientation (pc, k) with a standard deviation. */
    public static function pcMaxOrientationScalePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_max_orientation_scale_propagate', false, $value, $stdDev, $correlation, 6, 2);
    }

    /** Maximum Pc and scale over orientation (pc, k) with a standard deviation. */
    public static function pcMaxOrientationScalePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_max_orientation_scale_propagate_f32', true, $value, $stdDev, $correlation, 6, 2);
    }

    /** Pc bounds over orientation (lo, hi) with a standard deviation. */
    public static function pcOrientationBoundsPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_orientation_bounds_propagate', false, $value, $stdDev, $correlation, 6, 2);
    }

    /** Pc bounds over orientation (lo, hi) with a standard deviation. */
    public static function pcOrientationBoundsPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_orientation_bounds_propagate_f32', true, $value, $stdDev, $correlation, 6, 2);
    }

    /** Equal-area-square Pc with a standard deviation. */
    public static function pcEqualAreaSquarePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_equal_area_square_propagate', false, $value, $stdDev, $correlation, 6, 1);
    }

    /** Equal-area-square Pc with a standard deviation. */
    public static function pcEqualAreaSquarePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_equal_area_square_propagate_f32', true, $value, $stdDev, $correlation, 6, 1);
    }

    /** Scaled small-radius Pc with a standard deviation. */
    public static function pcSmallRadiusScaledPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_small_radius_scaled_propagate', false, $value, $stdDev, $correlation, 7, 1);
    }

    /** Scaled small-radius Pc with a standard deviation. */
    public static function pcSmallRadiusScaledPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_small_radius_scaled_propagate_f32', true, $value, $stdDev, $correlation, 7, 1);
    }

    /** Dilution scales (lo, hi) with a standard deviation. */
    public static function pcDilutionScalesPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_dilution_scales_propagate', false, $value, $stdDev, $correlation, 7, 2);
    }

    /** Dilution scales (lo, hi) with a standard deviation. */
    public static function pcDilutionScalesPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_pc_dilution_scales_propagate_f32', true, $value, $stdDev, $correlation, 7, 2);
    }

    /** Closest approach (miss, speed, time) with a standard deviation. */
    public static function closestApproachPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_closest_approach_propagate', false, $value, $stdDev, $correlation, 12, 3);
    }

    /** Closest approach (miss, speed, time) with a standard deviation. */
    public static function closestApproachPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_closest_approach_propagate_f32', true, $value, $stdDev, $correlation, 12, 3);
    }

    /** Encounter frame (nine numbers) with a standard deviation. */
    public static function encounterFramePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_frame_propagate', false, $value, $stdDev, $correlation, 12, 9);
    }

    /** Encounter frame (nine numbers) with a standard deviation. */
    public static function encounterFramePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_frame_propagate_f32', true, $value, $stdDev, $correlation, 12, 9);
    }

    /** RTN frame (nine numbers) with a standard deviation. */
    public static function rtnFramePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_rtn_frame_propagate', false, $value, $stdDev, $correlation, 6, 9);
    }

    /** RTN frame (nine numbers) with a standard deviation. */
    public static function rtnFramePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_rtn_frame_propagate_f32', true, $value, $stdDev, $correlation, 6, 9);
    }

    /** Covariance from RTN to inertial (six numbers) with a standard deviation. */
    public static function covRtnToInertialPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_cov_rtn_to_inertial_propagate', false, $value, $stdDev, $correlation, 12, 6);
    }

    /** Covariance from RTN to inertial (six numbers) with a standard deviation. */
    public static function covRtnToInertialPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_cov_rtn_to_inertial_propagate_f32', true, $value, $stdDev, $correlation, 12, 6);
    }

    /** Covariance from inertial to RTN (six numbers) with a standard deviation. */
    public static function covInertialToRtnPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_cov_inertial_to_rtn_propagate', false, $value, $stdDev, $correlation, 12, 6);
    }

    /** Covariance from inertial to RTN (six numbers) with a standard deviation. */
    public static function covInertialToRtnPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_cov_inertial_to_rtn_propagate_f32', true, $value, $stdDev, $correlation, 12, 6);
    }

    /** Encounter plane from RTN covariances (five numbers) with a standard deviation. */
    public static function encounterPlaneRtnPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_plane_rtn_propagate', false, $value, $stdDev, $correlation, 24, 5);
    }

    /** Encounter plane from RTN covariances (five numbers) with a standard deviation. */
    public static function encounterPlaneRtnPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_plane_rtn_propagate_f32', true, $value, $stdDev, $correlation, 24, 5);
    }

    /** Encounter plane (five numbers) with a standard deviation. */
    public static function encounterPlanePropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_plane_propagate', false, $value, $stdDev, $correlation, 24, 5);
    }

    /** Encounter plane (five numbers) with a standard deviation. */
    public static function encounterPlanePropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_encounter_plane_propagate_f32', true, $value, $stdDev, $correlation, 24, 5);
    }

    /** Relative state in RTN (six numbers) with a standard deviation. */
    public static function relativeStateRtnPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_relative_state_rtn_propagate', false, $value, $stdDev, $correlation, 12, 6);
    }

    /** Relative state in RTN (six numbers) with a standard deviation. */
    public static function relativeStateRtnPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_relative_state_rtn_propagate_f32', true, $value, $stdDev, $correlation, 12, 6);
    }

    /** Miss vector in RTN (three numbers) with a standard deviation. */
    public static function missVectorRtnPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_miss_vector_rtn_propagate', false, $value, $stdDev, $correlation, 12, 3);
    }

    /** Miss vector in RTN (three numbers) with a standard deviation. */
    public static function missVectorRtnPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_miss_vector_rtn_propagate_f32', true, $value, $stdDev, $correlation, 12, 3);
    }

    /** Mahalanobis distance with a standard deviation. */
    public static function mahalanobis2dPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_mahalanobis_2d_propagate', false, $value, $stdDev, $correlation, 5, 1);
    }

    /** Mahalanobis distance with a standard deviation. */
    public static function mahalanobis2dPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_mahalanobis_2d_propagate_f32', true, $value, $stdDev, $correlation, 5, 1);
    }

    /** Ellipsoid entry and exit times (two numbers) with a standard deviation. */
    public static function ellipsoidEntryExitPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_ellipsoid_entry_exit_propagate', false, $value, $stdDev, $correlation, 9, 2);
    }

    /** Ellipsoid entry and exit times (two numbers) with a standard deviation. */
    public static function ellipsoidEntryExitPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_ellipsoid_entry_exit_propagate_f32', true, $value, $stdDev, $correlation, 9, 2);
    }

    /** Ellipsoid duration with a standard deviation. */
    public static function ellipsoidDurationPropagate(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_ellipsoid_duration_propagate', false, $value, $stdDev, $correlation, 9, 1);
    }

    /** Ellipsoid duration with a standard deviation. */
    public static function ellipsoidDurationPropagateF32(array $value, array $stdDev, ?array $correlation = null): Propagated
    {
        return Marshal::propagate('rm_conjunction_ellipsoid_duration_propagate_f32', true, $value, $stdDev, $correlation, 9, 1);
    }

    /** pcFosterU */
    public static function pcFosterU(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_foster_u', false, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** pcFosterF32U */
    public static function pcFosterF32U(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_foster_f32_u', true, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** pcChanU */
    public static function pcChanU(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_chan_u', false, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** pcChanF32U */
    public static function pcChanF32U(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_chan_f32_u', true, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** pcSmallRadiusU */
    public static function pcSmallRadiusU(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_small_radius_u', false, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** pcSmallRadiusF32U */
    public static function pcSmallRadiusF32U(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_small_radius_f32_u', true, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** principal2dU */
    public static function principal2dU(Measured $sxx, Measured $sxy, Measured $syy): MeasuredPrincipal2Out
    {
        return Marshal::call('rm_conjunction_principal_2d_u', false, [Marshal::byValue($sxx), Marshal::byValue($sxy), Marshal::byValue($syy)], MeasuredPrincipal2Out::class);
    }

    /** principal2dF32U */
    public static function principal2dF32U(Measured $sxx, Measured $sxy, Measured $syy): MeasuredPrincipal2Out
    {
        return Marshal::call('rm_conjunction_principal_2d_f32_u', true, [Marshal::byValue($sxx), Marshal::byValue($sxy), Marshal::byValue($syy)], MeasuredPrincipal2Out::class);
    }

    /** normalIntervalU */
    public static function normalIntervalU(Measured $lo, Measured $hi): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_interval_u', false, [Marshal::byValue($lo), Marshal::byValue($hi)], MeasuredOut::class);
    }

    /** normalIntervalF32U */
    public static function normalIntervalF32U(Measured $lo, Measured $hi): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_interval_f32_u', true, [Marshal::byValue($lo), Marshal::byValue($hi)], MeasuredOut::class);
    }

    /** normalCentredU */
    public static function normalCentredU(Measured $centre, Measured $half): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_centred_u', false, [Marshal::byValue($centre), Marshal::byValue($half)], MeasuredOut::class);
    }

    /** normalCentredF32U */
    public static function normalCentredF32U(Measured $centre, Measured $half): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_centred_f32_u', true, [Marshal::byValue($centre), Marshal::byValue($half)], MeasuredOut::class);
    }

    /** normalUpperTailU */
    public static function normalUpperTailU(Measured $x): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_upper_tail_u', false, [Marshal::byValue($x)], MeasuredOut::class);
    }

    /** normalUpperTailF32U */
    public static function normalUpperTailF32U(Measured $x): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_upper_tail_f32_u', true, [Marshal::byValue($x)], MeasuredOut::class);
    }

    /** normalUpperQuantileU */
    public static function normalUpperQuantileU(Measured $q): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_upper_quantile_u', false, [Marshal::byValue($q)], MeasuredOut::class);
    }

    /** normalUpperQuantileF32U */
    public static function normalUpperQuantileF32U(Measured $q): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_upper_quantile_f32_u', true, [Marshal::byValue($q)], MeasuredOut::class);
    }

    /** normalQuantileU */
    public static function normalQuantileU(Measured $p): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_quantile_u', false, [Marshal::byValue($p)], MeasuredOut::class);
    }

    /** normalQuantileF32U */
    public static function normalQuantileF32U(Measured $p): MeasuredOut
    {
        return Marshal::call('rm_conjunction_normal_quantile_f32_u', true, [Marshal::byValue($p)], MeasuredOut::class);
    }

    /** apsisGapU */
    public static function apsisGapU(Measured $a1, Measured $e1, Measured $a2, Measured $e2): MeasuredOut
    {
        return Marshal::call('rm_conjunction_apsis_gap_u', false, [Marshal::byValue($a1), Marshal::byValue($e1), Marshal::byValue($a2), Marshal::byValue($e2)], MeasuredOut::class);
    }

    /** apsisGapF32U */
    public static function apsisGapF32U(Measured $a1, Measured $e1, Measured $a2, Measured $e2): MeasuredOut
    {
        return Marshal::call('rm_conjunction_apsis_gap_f32_u', true, [Marshal::byValue($a1), Marshal::byValue($e1), Marshal::byValue($a2), Marshal::byValue($e2)], MeasuredOut::class);
    }

    /** encounterDurationU */
    public static function encounterDurationU(Measured $miss, Measured $speed, Measured $d): MeasuredOut
    {
        return Marshal::call('rm_conjunction_encounter_duration_u', false, [Marshal::byValue($miss), Marshal::byValue($speed), Marshal::byValue($d)], MeasuredOut::class);
    }

    /** encounterDurationF32U */
    public static function encounterDurationF32U(Measured $miss, Measured $speed, Measured $d): MeasuredOut
    {
        return Marshal::call('rm_conjunction_encounter_duration_f32_u', true, [Marshal::byValue($miss), Marshal::byValue($speed), Marshal::byValue($d)], MeasuredOut::class);
    }

    /** pcMaxSmallRadiusU */
    public static function pcMaxSmallRadiusU(MeasuredEncounter $e, Measured $r): MeasuredPcMaxOut
    {
        return Marshal::call('rm_conjunction_pc_max_small_radius_u', false, [$e, Marshal::byValue($r)], MeasuredPcMaxOut::class);
    }

    /** pcMaxSmallRadiusF32U */
    public static function pcMaxSmallRadiusF32U(MeasuredEncounter $e, Measured $r): MeasuredPcMaxOut
    {
        return Marshal::call('rm_conjunction_pc_max_small_radius_f32_u', true, [$e, Marshal::byValue($r)], MeasuredPcMaxOut::class);
    }

    /** pcMaxMajorAxisU */
    public static function pcMaxMajorAxisU(MeasuredEncounter $e, Measured $r): MeasuredPcMaxOut
    {
        return Marshal::call('rm_conjunction_pc_max_major_axis_u', false, [$e, Marshal::byValue($r)], MeasuredPcMaxOut::class);
    }

    /** pcMaxMajorAxisF32U */
    public static function pcMaxMajorAxisF32U(MeasuredEncounter $e, Measured $r): MeasuredPcMaxOut
    {
        return Marshal::call('rm_conjunction_pc_max_major_axis_f32_u', true, [$e, Marshal::byValue($r)], MeasuredPcMaxOut::class);
    }

    /** pcMaxOrientationScaleU */
    public static function pcMaxOrientationScaleU(MeasuredEncounter $e, Measured $r): MeasuredPcMaxOut
    {
        return Marshal::call('rm_conjunction_pc_max_orientation_scale_u', false, [$e, Marshal::byValue($r)], MeasuredPcMaxOut::class);
    }

    /** pcMaxOrientationScaleF32U */
    public static function pcMaxOrientationScaleF32U(MeasuredEncounter $e, Measured $r): MeasuredPcMaxOut
    {
        return Marshal::call('rm_conjunction_pc_max_orientation_scale_f32_u', true, [$e, Marshal::byValue($r)], MeasuredPcMaxOut::class);
    }

    /** pcOrientationBoundsU */
    public static function pcOrientationBoundsU(MeasuredEncounter $e, Measured $r): MeasuredPairOut
    {
        return Marshal::call('rm_conjunction_pc_orientation_bounds_u', false, [$e, Marshal::byValue($r)], MeasuredPairOut::class);
    }

    /** pcOrientationBoundsF32U */
    public static function pcOrientationBoundsF32U(MeasuredEncounter $e, Measured $r): MeasuredPairOut
    {
        return Marshal::call('rm_conjunction_pc_orientation_bounds_f32_u', true, [$e, Marshal::byValue($r)], MeasuredPairOut::class);
    }

    /** pcSmallRadiusScaledU */
    public static function pcSmallRadiusScaledU(MeasuredEncounter $e, Measured $r, Measured $k): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_small_radius_scaled_u', false, [$e, Marshal::byValue($r), Marshal::byValue($k)], MeasuredOut::class);
    }

    /** pcSmallRadiusScaledF32U */
    public static function pcSmallRadiusScaledF32U(MeasuredEncounter $e, Measured $r, Measured $k): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_small_radius_scaled_f32_u', true, [$e, Marshal::byValue($r), Marshal::byValue($k)], MeasuredOut::class);
    }

    /** pcDilutionScalesU */
    public static function pcDilutionScalesU(MeasuredEncounter $e, Measured $r, Measured $threshold): MeasuredPairOut
    {
        return Marshal::call('rm_conjunction_pc_dilution_scales_u', false, [$e, Marshal::byValue($r), Marshal::byValue($threshold)], MeasuredPairOut::class);
    }

    /** pcDilutionScalesF32U */
    public static function pcDilutionScalesF32U(MeasuredEncounter $e, Measured $r, Measured $threshold): MeasuredPairOut
    {
        return Marshal::call('rm_conjunction_pc_dilution_scales_f32_u', true, [$e, Marshal::byValue($r), Marshal::byValue($threshold)], MeasuredPairOut::class);
    }

    /** pcEqualAreaSquareU */
    public static function pcEqualAreaSquareU(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_equal_area_square_u', false, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }

    /** pcEqualAreaSquareF32U */
    public static function pcEqualAreaSquareF32U(MeasuredEncounter $e, Measured $r): MeasuredOut
    {
        return Marshal::call('rm_conjunction_pc_equal_area_square_f32_u', true, [$e, Marshal::byValue($r)], MeasuredOut::class);
    }
}
