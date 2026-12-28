// DO NOT EDIT: written by python3 -I tools/gen_kotlin.py from the Java sources.
// A change goes in the generator or in the Java package.

@file:Suppress("unused")

package com.ricemath.conjunction.kotlin

import com.ricemath.conjunction.Conjunction as JavaConjunction

/**
 * closest approach.
 *
 * C function: rm_conjunction_closest_approach.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the Approach result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun closestApproach(s1: State, s2: State): Approach = JavaConjunction.closestApproach(s1, s2)

/**
 * closest approach.
 *
 * C function: rm_conjunction_closest_approach_f32.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the ApproachF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun closestApproach(s1: StateF32, s2: StateF32): ApproachF32 = JavaConjunction.closestApproach(s1, s2)

/**
 * encounter frame.
 *
 * C function: rm_conjunction_encounter_frame.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the Frame result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterFrame(s1: State, s2: State): Frame = JavaConjunction.encounterFrame(s1, s2)

/**
 * encounter frame.
 *
 * C function: rm_conjunction_encounter_frame_f32.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the FrameF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterFrame(s1: StateF32, s2: StateF32): FrameF32 = JavaConjunction.encounterFrame(s1, s2)

/**
 * rtn frame.
 *
 * C function: rm_conjunction_rtn_frame.
 * @param s native s input in the units described by this class
 * @return the Frame result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun rtnFrame(s: State): Frame = JavaConjunction.rtnFrame(s)

/**
 * rtn frame.
 *
 * C function: rm_conjunction_rtn_frame_f32.
 * @param s native s input in the units described by this class
 * @return the FrameF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun rtnFrame(s: StateF32): FrameF32 = JavaConjunction.rtnFrame(s)

/**
 * cov rtn to inertial.
 *
 * C function: rm_conjunction_cov_rtn_to_inertial.
 * @param s native s input in the units described by this class
 * @param c native c input in the units described by this class
 * @return the Cov3 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun covRtnToInertial(s: State, c: Cov3): Cov3 = JavaConjunction.covRtnToInertial(s, c)

/**
 * cov rtn to inertial.
 *
 * C function: rm_conjunction_cov_rtn_to_inertial_f32.
 * @param s native s input in the units described by this class
 * @param c native c input in the units described by this class
 * @return the Cov3F32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun covRtnToInertial(s: StateF32, c: Cov3F32): Cov3F32 = JavaConjunction.covRtnToInertial(s, c)

/**
 * cov inertial to rtn.
 *
 * C function: rm_conjunction_cov_inertial_to_rtn.
 * @param s native s input in the units described by this class
 * @param c native c input in the units described by this class
 * @return the Cov3 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun covInertialToRtn(s: State, c: Cov3): Cov3 = JavaConjunction.covInertialToRtn(s, c)

/**
 * cov inertial to rtn.
 *
 * C function: rm_conjunction_cov_inertial_to_rtn_f32.
 * @param s native s input in the units described by this class
 * @param c native c input in the units described by this class
 * @return the Cov3F32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun covInertialToRtn(s: StateF32, c: Cov3F32): Cov3F32 = JavaConjunction.covInertialToRtn(s, c)

/**
 * encounter plane.
 *
 * C function: rm_conjunction_encounter_plane.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @param c1 native c1 input in the units described by this class
 * @param c2 native c2 input in the units described by this class
 * @return the Encounter result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterPlane(s1: State, s2: State, c1: Cov3, c2: Cov3): Encounter = JavaConjunction.encounterPlane(s1, s2, c1, c2)

/**
 * encounter plane.
 *
 * C function: rm_conjunction_encounter_plane_f32.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @param c1 native c1 input in the units described by this class
 * @param c2 native c2 input in the units described by this class
 * @return the EncounterF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterPlane(s1: StateF32, s2: StateF32, c1: Cov3F32, c2: Cov3F32): EncounterF32 = JavaConjunction.encounterPlane(s1, s2, c1, c2)

/**
 * principal 2d.
 *
 * C function: rm_conjunction_principal_2d.
 * @param sxx native sxx input in the units described by this class
 * @param sxy native sxy input in the units described by this class
 * @param syy native syy input in the units described by this class
 * @return the Principal2 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun principal2d(sxx: Double, sxy: Double, syy: Double): Principal2 = JavaConjunction.principal2d(sxx, sxy, syy)

/**
 * principal 2d.
 *
 * C function: rm_conjunction_principal_2d_f32.
 * @param sxx native sxx input in the units described by this class
 * @param sxy native sxy input in the units described by this class
 * @param syy native syy input in the units described by this class
 * @return the Principal2F32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun principal2d(sxx: Float, sxy: Float, syy: Float): Principal2F32 = JavaConjunction.principal2d(sxx, sxy, syy)

/**
 * Principal form (major variance, minor variance, angle). Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_principal_2d_propagate.
 * @param sxx the measured input sxx
 * @param sxy the measured input sxy
 * @param syy the measured input syy
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun principal2d(sxx: Measured, sxy: Measured, syy: Measured): UncertainPrincipal2 = JavaConjunction.principal2d(sxx, sxy, syy)

/**
 * mahalanobis 2d.
 *
 * C function: rm_conjunction_mahalanobis_2d.
 * @param e native e input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis2d(e: Encounter): Double = JavaConjunction.mahalanobis2d(e)

/**
 * mahalanobis 2d.
 *
 * C function: rm_conjunction_mahalanobis_2d_f32.
 * @param e native e input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis2d(e: EncounterF32): Float = JavaConjunction.mahalanobis2d(e)

/**
 * pc small radius.
 *
 * C function: rm_conjunction_pc_small_radius.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadius(e: Encounter, r: Double): Double = JavaConjunction.pcSmallRadius(e, r)

/**
 * pc small radius.
 *
 * C function: rm_conjunction_pc_small_radius_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadius(e: EncounterF32, r: Float): Float = JavaConjunction.pcSmallRadius(e, r)

/**
 * Small-radius Pc. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_small_radius_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadius(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult = JavaConjunction.pcSmallRadius(xm, zm, sxx, sxz, szz, r)

/**
 * normal interval.
 *
 * C function: rm_conjunction_normal_interval.
 * @param lo native lo input in the units described by this class
 * @param hi native hi input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalInterval(lo: Double, hi: Double): Double = JavaConjunction.normalInterval(lo, hi)

/**
 * normal interval.
 *
 * C function: rm_conjunction_normal_interval_f32.
 * @param lo native lo input in the units described by this class
 * @param hi native hi input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalInterval(lo: Float, hi: Float): Float = JavaConjunction.normalInterval(lo, hi)

/**
 * Normal interval probability. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_normal_interval_propagate.
 * @param lo the measured input lo
 * @param hi the measured input hi
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalInterval(lo: Measured, hi: Measured): UncertainResult = JavaConjunction.normalInterval(lo, hi)

/**
 * normal centred.
 *
 * C function: rm_conjunction_normal_centred.
 * @param centre native centre input in the units described by this class
 * @param half native half input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalCentred(centre: Double, half: Double): Double = JavaConjunction.normalCentred(centre, half)

/**
 * normal centred.
 *
 * C function: rm_conjunction_normal_centred_f32.
 * @param centre native centre input in the units described by this class
 * @param half native half input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalCentred(centre: Float, half: Float): Float = JavaConjunction.normalCentred(centre, half)

/**
 * Normal centred interval probability. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_normal_centred_propagate.
 * @param centre the measured input centre
 * @param half the measured input half
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalCentred(centre: Measured, half: Measured): UncertainResult = JavaConjunction.normalCentred(centre, half)

/**
 * pc foster.
 *
 * C function: rm_conjunction_pc_foster.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcFoster(e: Encounter, r: Double): Double = JavaConjunction.pcFoster(e, r)

/**
 * pc foster.
 *
 * C function: rm_conjunction_pc_foster_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcFoster(e: EncounterF32, r: Float): Float = JavaConjunction.pcFoster(e, r)

/**
 * Pc of Foster. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_foster_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcFoster(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult = JavaConjunction.pcFoster(xm, zm, sxx, sxz, szz, r)

/**
 * pc chan.
 *
 * C function: rm_conjunction_pc_chan.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcChan(e: Encounter, r: Double): Double = JavaConjunction.pcChan(e, r)

/**
 * pc chan.
 *
 * C function: rm_conjunction_pc_chan_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcChan(e: EncounterF32, r: Float): Float = JavaConjunction.pcChan(e, r)

/**
 * Pc of Chan. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_chan_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcChan(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult = JavaConjunction.pcChan(xm, zm, sxx, sxz, szz, r)

/**
 * pc equal area square.
 *
 * C function: rm_conjunction_pc_equal_area_square.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcEqualAreaSquare(e: Encounter, r: Double): Double = JavaConjunction.pcEqualAreaSquare(e, r)

/**
 * pc equal area square.
 *
 * C function: rm_conjunction_pc_equal_area_square_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcEqualAreaSquare(e: EncounterF32, r: Float): Float = JavaConjunction.pcEqualAreaSquare(e, r)

/**
 * Equal-area-square Pc. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_equal_area_square_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcEqualAreaSquare(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainResult = JavaConjunction.pcEqualAreaSquare(xm, zm, sxx, sxz, szz, r)

/**
 * pc max small radius.
 *
 * C function: rm_conjunction_pc_max_small_radius.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PcMax result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxSmallRadius(e: Encounter, r: Double): PcMax = JavaConjunction.pcMaxSmallRadius(e, r)

/**
 * pc max small radius.
 *
 * C function: rm_conjunction_pc_max_small_radius_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PcMaxF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxSmallRadius(e: EncounterF32, r: Float): PcMaxF32 = JavaConjunction.pcMaxSmallRadius(e, r)

/**
 * Maximum Pc and scale (pc, k). Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_max_small_radius_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxSmallRadius(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPcMax = JavaConjunction.pcMaxSmallRadius(xm, zm, sxx, sxz, szz, r)

/**
 * apsis gap.
 *
 * C function: rm_conjunction_apsis_gap.
 * @param a1 native a1 input in the units described by this class
 * @param e1 native e1 input in the units described by this class
 * @param a2 native a2 input in the units described by this class
 * @param e2 native e2 input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun apsisGap(a1: Double, e1: Double, a2: Double, e2: Double): Double = JavaConjunction.apsisGap(a1, e1, a2, e2)

/**
 * apsis gap.
 *
 * C function: rm_conjunction_apsis_gap_f32.
 * @param a1 native a1 input in the units described by this class
 * @param e1 native e1 input in the units described by this class
 * @param a2 native a2 input in the units described by this class
 * @param e2 native e2 input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun apsisGap(a1: Float, e1: Float, a2: Float, e2: Float): Float = JavaConjunction.apsisGap(a1, e1, a2, e2)

/**
 * Apsis gap. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_apsis_gap_propagate.
 * @param a1 the measured input a1
 * @param e1 the measured input e1
 * @param a2 the measured input a2
 * @param e2 the measured input e2
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun apsisGap(a1: Measured, e1: Measured, a2: Measured, e2: Measured): UncertainResult = JavaConjunction.apsisGap(a1, e1, a2, e2)

/**
 * encounter duration.
 *
 * C function: rm_conjunction_encounter_duration.
 * @param miss native miss input in the units described by this class
 * @param speed native speed input in the units described by this class
 * @param d native d input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterDuration(miss: Double, speed: Double, d: Double): Double = JavaConjunction.encounterDuration(miss, speed, d)

/**
 * encounter duration.
 *
 * C function: rm_conjunction_encounter_duration_f32.
 * @param miss native miss input in the units described by this class
 * @param speed native speed input in the units described by this class
 * @param d native d input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterDuration(miss: Float, speed: Float, d: Float): Float = JavaConjunction.encounterDuration(miss, speed, d)

/**
 * Encounter duration. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_encounter_duration_propagate.
 * @param miss the measured input miss
 * @param speed the measured input speed
 * @param d the measured input d
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterDuration(miss: Measured, speed: Measured, d: Measured): UncertainResult = JavaConjunction.encounterDuration(miss, speed, d)

/**
 * pc orientation bounds.
 *
 * C function: rm_conjunction_pc_orientation_bounds.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the Pair result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcOrientationBounds(e: Encounter, r: Double): Pair = JavaConjunction.pcOrientationBounds(e, r)

/**
 * pc orientation bounds.
 *
 * C function: rm_conjunction_pc_orientation_bounds_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PairF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcOrientationBounds(e: EncounterF32, r: Float): PairF32 = JavaConjunction.pcOrientationBounds(e, r)

/**
 * Pc bounds over orientation (lo, hi). Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_orientation_bounds_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcOrientationBounds(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPair = JavaConjunction.pcOrientationBounds(xm, zm, sxx, sxz, szz, r)

/**
 * pc max major axis.
 *
 * C function: rm_conjunction_pc_max_major_axis.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PcMax result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxMajorAxis(e: Encounter, r: Double): PcMax = JavaConjunction.pcMaxMajorAxis(e, r)

/**
 * pc max major axis.
 *
 * C function: rm_conjunction_pc_max_major_axis_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PcMaxF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxMajorAxis(e: EncounterF32, r: Float): PcMaxF32 = JavaConjunction.pcMaxMajorAxis(e, r)

/**
 * Maximum Pc and scale with the major axis (pc, k). Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_max_major_axis_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxMajorAxis(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPcMax = JavaConjunction.pcMaxMajorAxis(xm, zm, sxx, sxz, szz, r)

/**
 * pc max orientation scale.
 *
 * C function: rm_conjunction_pc_max_orientation_scale.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PcMax result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxOrientationScale(e: Encounter, r: Double): PcMax = JavaConjunction.pcMaxOrientationScale(e, r)

/**
 * pc max orientation scale.
 *
 * C function: rm_conjunction_pc_max_orientation_scale_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @return the PcMaxF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxOrientationScale(e: EncounterF32, r: Float): PcMaxF32 = JavaConjunction.pcMaxOrientationScale(e, r)

/**
 * Maximum Pc and scale over orientation (pc, k). Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_max_orientation_scale_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxOrientationScale(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured): UncertainPcMax = JavaConjunction.pcMaxOrientationScale(xm, zm, sxx, sxz, szz, r)

/**
 * pc small radius scaled.
 *
 * C function: rm_conjunction_pc_small_radius_scaled.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @param k native k input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadiusScaled(e: Encounter, r: Double, k: Double): Double = JavaConjunction.pcSmallRadiusScaled(e, r, k)

/**
 * pc small radius scaled.
 *
 * C function: rm_conjunction_pc_small_radius_scaled_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @param k native k input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadiusScaled(e: EncounterF32, r: Float, k: Float): Float = JavaConjunction.pcSmallRadiusScaled(e, r, k)

/**
 * Scaled small-radius Pc. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_small_radius_scaled_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @param k the measured input k
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadiusScaled(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured, k: Measured): UncertainResult = JavaConjunction.pcSmallRadiusScaled(xm, zm, sxx, sxz, szz, r, k)

/**
 * pc dilution scales.
 *
 * C function: rm_conjunction_pc_dilution_scales.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @param threshold native threshold input in the units described by this class
 * @return the Pair result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcDilutionScales(e: Encounter, r: Double, threshold: Double): Pair = JavaConjunction.pcDilutionScales(e, r, threshold)

/**
 * pc dilution scales.
 *
 * C function: rm_conjunction_pc_dilution_scales_f32.
 * @param e native e input in the units described by this class
 * @param r native r input in the units described by this class
 * @param threshold native threshold input in the units described by this class
 * @return the PairF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcDilutionScales(e: EncounterF32, r: Float, threshold: Float): PairF32 = JavaConjunction.pcDilutionScales(e, r, threshold)

/**
 * Dilution scales (lo, hi). Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_pc_dilution_scales_propagate.
 * @param xm the measured input xm
 * @param zm the measured input zm
 * @param sxx the measured input sxx
 * @param sxz the measured input sxz
 * @param szz the measured input szz
 * @param r the measured input r
 * @param threshold the measured input threshold
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcDilutionScales(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured, r: Measured, threshold: Measured): UncertainPair = JavaConjunction.pcDilutionScales(xm, zm, sxx, sxz, szz, r, threshold)

/**
 * normal upper tail.
 *
 * C function: rm_conjunction_normal_upper_tail.
 * @param x native x input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperTail(x: Double): Double = JavaConjunction.normalUpperTail(x)

/**
 * normal upper tail.
 *
 * C function: rm_conjunction_normal_upper_tail_f32.
 * @param x native x input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperTail(x: Float): Float = JavaConjunction.normalUpperTail(x)

/**
 * Normal upper tail, input x. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_normal_upper_tail_propagate.
 * @param x the measured input x
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperTail(x: Measured): UncertainResult = JavaConjunction.normalUpperTail(x)

/**
 * normal upper quantile.
 *
 * C function: rm_conjunction_normal_upper_quantile.
 * @param q native q input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperQuantile(q: Double): Double = JavaConjunction.normalUpperQuantile(q)

/**
 * normal upper quantile.
 *
 * C function: rm_conjunction_normal_upper_quantile_f32.
 * @param q native q input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperQuantile(q: Float): Float = JavaConjunction.normalUpperQuantile(q)

/**
 * Normal upper quantile, input q. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_normal_upper_quantile_propagate.
 * @param q the measured input q
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperQuantile(q: Measured): UncertainResult = JavaConjunction.normalUpperQuantile(q)

/**
 * normal quantile.
 *
 * C function: rm_conjunction_normal_quantile.
 * @param p native p input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalQuantile(p: Double): Double = JavaConjunction.normalQuantile(p)

/**
 * normal quantile.
 *
 * C function: rm_conjunction_normal_quantile_f32.
 * @param p native p input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalQuantile(p: Float): Float = JavaConjunction.normalQuantile(p)

/**
 * Normal quantile, input p. Uses one measured value per input in plain order.
 *
 * C function: rm_conjunction_normal_quantile_propagate.
 * @param p the measured input p
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalQuantile(p: Measured): UncertainResult = JavaConjunction.normalQuantile(p)

/**
 * ellipsoid entry exit.
 *
 * C function: rm_conjunction_ellipsoid_entry_exit.
 * @param dr native dr input in the units described by this class
 * @param dv native dv input in the units described by this class
 * @param axes native axes input in the units described by this class
 * @return the Pair result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun ellipsoidEntryExit(dr: Vec3, dv: Vec3, axes: Vec3): Pair = JavaConjunction.ellipsoidEntryExit(dr, dv, axes)

/**
 * ellipsoid entry exit.
 *
 * C function: rm_conjunction_ellipsoid_entry_exit_f32.
 * @param dr native dr input in the units described by this class
 * @param dv native dv input in the units described by this class
 * @param axes native axes input in the units described by this class
 * @return the PairF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun ellipsoidEntryExit(dr: Vec3F32, dv: Vec3F32, axes: Vec3F32): PairF32 = JavaConjunction.ellipsoidEntryExit(dr, dv, axes)

/**
 * ellipsoid duration.
 *
 * C function: rm_conjunction_ellipsoid_duration.
 * @param dr native dr input in the units described by this class
 * @param dv native dv input in the units described by this class
 * @param axes native axes input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun ellipsoidDuration(dr: Vec3, dv: Vec3, axes: Vec3): Double = JavaConjunction.ellipsoidDuration(dr, dv, axes)

/**
 * ellipsoid duration.
 *
 * C function: rm_conjunction_ellipsoid_duration_f32.
 * @param dr native dr input in the units described by this class
 * @param dv native dv input in the units described by this class
 * @param axes native axes input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun ellipsoidDuration(dr: Vec3F32, dv: Vec3F32, axes: Vec3F32): Float = JavaConjunction.ellipsoidDuration(dr, dv, axes)

/**
 * Monte Carlo collision probability from caller supplied standard normal draws.
 *
 * C function: rm_conjunction_pc_monte_carlo.
 * @param relative the mean relative state at a common epoch
 * @param covariance 36 values, row major, ordered rx ry rz vx vy vz
 * @param r the positive combined radius in L
 * @param normals six independent standard normals for each draw
 * @param alpha the two sided failure probability, strictly between zero and one
 * @return the MonteCarlo result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMonteCarlo(relative: State, covariance: DoubleArray, r: Double, normals: DoubleArray, alpha: Double): MonteCarlo = JavaConjunction.pcMonteCarlo(relative, covariance, r, normals, alpha)

/**
 * Single precision Monte Carlo collision probability from caller supplied standard normal draws.
 *
 * C function: rm_conjunction_pc_monte_carlo_f32.
 * @param relative the mean relative state at a common epoch
 * @param covariance 36 values, row major, ordered rx ry rz vx vy vz
 * @param r the positive combined radius in L
 * @param normals six independent standard normals for each draw
 * @param alpha the two sided failure probability, strictly between zero and one
 * @return the MonteCarloF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMonteCarlo(relative: StateF32, covariance: FloatArray, r: Float, normals: FloatArray, alpha: Float): MonteCarloF32 = JavaConjunction.pcMonteCarlo(relative, covariance, r, normals, alpha)

/**
 * encounter plane rtn.
 *
 * C function: rm_conjunction_encounter_plane_rtn.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @param c1Rtn native c1Rtn input in the units described by this class
 * @param c2Rtn native c2Rtn input in the units described by this class
 * @return the Encounter result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterPlaneRtn(s1: State, s2: State, c1Rtn: Cov3, c2Rtn: Cov3): Encounter = JavaConjunction.encounterPlaneRtn(s1, s2, c1Rtn, c2Rtn)

/**
 * encounter plane rtn.
 *
 * C function: rm_conjunction_encounter_plane_rtn_f32.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @param c1Rtn native c1Rtn input in the units described by this class
 * @param c2Rtn native c2Rtn input in the units described by this class
 * @return the EncounterF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterPlaneRtn(s1: StateF32, s2: StateF32, c1Rtn: Cov3F32, c2Rtn: Cov3F32): EncounterF32 = JavaConjunction.encounterPlaneRtn(s1, s2, c1Rtn, c2Rtn)

/**
 * relative state rtn.
 *
 * C function: rm_conjunction_relative_state_rtn.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the State result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun relativeStateRtn(s1: State, s2: State): State = JavaConjunction.relativeStateRtn(s1, s2)

/**
 * relative state rtn.
 *
 * C function: rm_conjunction_relative_state_rtn_f32.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the StateF32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun relativeStateRtn(s1: StateF32, s2: StateF32): StateF32 = JavaConjunction.relativeStateRtn(s1, s2)

/**
 * miss vector rtn.
 *
 * C function: rm_conjunction_miss_vector_rtn.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the Vec3 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun missVectorRtn(s1: State, s2: State): Vec3 = JavaConjunction.missVectorRtn(s1, s2)

/**
 * miss vector rtn.
 *
 * C function: rm_conjunction_miss_vector_rtn_f32.
 * @param s1 native s1 input in the units described by this class
 * @param s2 native s2 input in the units described by this class
 * @return the Vec3F32 result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun missVectorRtn(s1: StateF32, s2: StateF32): Vec3F32 = JavaConjunction.missVectorRtn(s1, s2)

/**
 * distance in standard deviations between two states with covariances.
 *
 * C function: rm_conjunction_mahalanobis_3d.
 * @param r1 native r1 input in the units described by this class
 * @param r2 native r2 input in the units described by this class
 * @param c1 native c1 input in the units described by this class
 * @param c2 native c2 input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis3d(r1: Vec3, r2: Vec3, c1: Cov3, c2: Cov3): Double = JavaConjunction.mahalanobis3d(r1, r2, c1, c2)

/**
 * distance in standard deviations between two states with covariances.
 *
 * C function: rm_conjunction_mahalanobis_3d_f32.
 * @param r1 native r1 input in the units described by this class
 * @param r2 native r2 input in the units described by this class
 * @param c1 native c1 input in the units described by this class
 * @param c2 native c2 input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis3d(r1: Vec3F32, r2: Vec3F32, c1: Cov3F32, c2: Cov3F32): Float = JavaConjunction.mahalanobis3d(r1, r2, c1, c2)

/**
 * distance in standard deviations for one miss vector and one combined covariance.
 *
 * C function: rm_conjunction_mahalanobis_3d_combined.
 * @param r native r input in the units described by this class
 * @param c native c input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis3dCombined(r: Vec3, c: Cov3): Double = JavaConjunction.mahalanobis3dCombined(r, c)

/**
 * distance in standard deviations for one miss vector and one combined covariance.
 *
 * C function: rm_conjunction_mahalanobis_3d_combined_f32.
 * @param r native r input in the units described by this class
 * @param c native c input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis3dCombined(r: Vec3F32, c: Cov3F32): Float = JavaConjunction.mahalanobis3dCombined(r, c)

/**
 * chance that a three-dimensional normal error is at least d standard deviations long.
 *
 * C function: rm_conjunction_mahalanobis_3d_tail.
 * @param d native d input in the units described by this class
 * @return the double result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis3dTail(d: Double): Double = JavaConjunction.mahalanobis3dTail(d)

/**
 * chance that a three-dimensional normal error is at least d standard deviations long.
 *
 * C function: rm_conjunction_mahalanobis_3d_tail_f32.
 * @param d native d input in the units described by this class
 * @return the float result, copied into Java memory
 * @throws ConjunctionException when the C library rejects the input
 */
fun mahalanobis3dTail(d: Float): Float = JavaConjunction.mahalanobis3dTail(d)

/**
 *
 *
 * C function: rm_conjunction_version.
 * @throws ConjunctionException when the C library rejects the input
 */
fun version(): String = JavaConjunction.version()

/**
 * Decodes a C status, for interoperability with existing C callers.
 *
 * C function: rm_conjunction_error_kind.
 * @param code an encoded C status
 * @return the error kind
 * @throws ConjunctionException when the C library rejects the input
 */
fun errorKind(code: Int): ErrorKind = JavaConjunction.errorKind(code)

/**
 *
 *
 * C function: rm_conjunction_error_kind_name.
 * @throws ConjunctionException when the C library rejects the input
 */
fun errorKindName(code: Int): String = JavaConjunction.errorKindName(code)

/**
 * Pc of Foster. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_foster_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcFosterPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.pcFosterPropagate(value, stdDev, correlation)

/**
 * Pc of Chan. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_chan_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcChanPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.pcChanPropagate(value, stdDev, correlation)

/**
 * Small-radius Pc. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_small_radius_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadiusPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.pcSmallRadiusPropagate(value, stdDev, correlation)

/**
 * Principal form (major variance, minor variance, angle). Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_principal_2d_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun principal2dPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainPrincipal2 = JavaConjunction.principal2dPropagate(value, stdDev, correlation)

/**
 * Normal interval probability. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_normal_interval_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalIntervalPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.normalIntervalPropagate(value, stdDev, correlation)

/**
 * Normal centred interval probability. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_normal_centred_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalCentredPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.normalCentredPropagate(value, stdDev, correlation)

/**
 * Normal upper tail, input x. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_normal_upper_tail_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperTailPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.normalUpperTailPropagate(value, stdDev, correlation)

/**
 * Normal upper quantile, input q. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_normal_upper_quantile_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalUpperQuantilePropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.normalUpperQuantilePropagate(value, stdDev, correlation)

/**
 * Normal quantile, input p. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_normal_quantile_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun normalQuantilePropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.normalQuantilePropagate(value, stdDev, correlation)

/**
 * Apsis gap. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_apsis_gap_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun apsisGapPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.apsisGapPropagate(value, stdDev, correlation)

/**
 * Encounter duration. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_encounter_duration_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun encounterDurationPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.encounterDurationPropagate(value, stdDev, correlation)

/**
 * Maximum Pc and scale (pc, k). Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_max_small_radius_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxSmallRadiusPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainPcMax = JavaConjunction.pcMaxSmallRadiusPropagate(value, stdDev, correlation)

/**
 * Maximum Pc and scale with the major axis (pc, k). Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_max_major_axis_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxMajorAxisPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainPcMax = JavaConjunction.pcMaxMajorAxisPropagate(value, stdDev, correlation)

/**
 * Maximum Pc and scale over orientation (pc, k). Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_max_orientation_scale_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcMaxOrientationScalePropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainPcMax = JavaConjunction.pcMaxOrientationScalePropagate(value, stdDev, correlation)

/**
 * Pc bounds over orientation (lo, hi). Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_orientation_bounds_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcOrientationBoundsPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainPair = JavaConjunction.pcOrientationBoundsPropagate(value, stdDev, correlation)

/**
 * Equal-area-square Pc. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_equal_area_square_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcEqualAreaSquarePropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.pcEqualAreaSquarePropagate(value, stdDev, correlation)

/**
 * Scaled small-radius Pc. Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_small_radius_scaled_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcSmallRadiusScaledPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainResult = JavaConjunction.pcSmallRadiusScaledPropagate(value, stdDev, correlation)

/**
 * Dilution scales (lo, hi). Takes arrays and a correlation matrix.
 *
 * C function: rm_conjunction_pc_dilution_scales_propagate.
 * @param value the nominal values, in the order of the plain function
 * @param stdDev the standard deviations, in the same units, zero for an exact input
 * @param correlation a symmetric square matrix with unit diagonal, or null
 * @return the result with its uncertainty
 * @throws ConjunctionException when the C library rejects the input
 */
fun pcDilutionScalesPropagate(value: DoubleArray, stdDev: DoubleArray, correlation: Array<DoubleArray>? = null): UncertainPair = JavaConjunction.pcDilutionScalesPropagate(value, stdDev, correlation)
