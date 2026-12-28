// DO NOT EDIT: written by python3 -I tools/gen_swift.py from the C headers.
// A change goes in the generator or in the headers.

import CRiceMathConjunction

/// Time, length and speed.
public func closestApproach(_ s1: State, _ s2: State) throws -> Approach {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_approach()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_closest_approach(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Approach(c: out)
}

/// closestApproach
public func closestApproach(_ s1: StateF32, _ s2: StateF32) throws -> ApproachF32 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_approach_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_closest_approach_f32(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return ApproachF32(c: out)
}

/// Dimensionless encounter axes.
public func encounterFrame(_ s1: State, _ s2: State) throws -> Frame {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_frame()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_frame(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Frame(c: out)
}

/// encounterFrame
public func encounterFrame(_ s1: StateF32, _ s2: StateF32) throws -> FrameF32 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_frame_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_frame_f32(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return FrameF32(c: out)
}

/// Dimensionless RTN axes.
public func rtnFrame(_ s: State) throws -> Frame {
    var sC = s.cValue
    var out = rm_conjunction_frame()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_rtn_frame(&sC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Frame(c: out)
}

/// rtnFrame
public func rtnFrame(_ s: StateF32) throws -> FrameF32 {
    var sC = s.cValue
    var out = rm_conjunction_frame_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_rtn_frame_f32(&sC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return FrameF32(c: out)
}

/// Inertial covariance in L^2.
public func covRtnToInertial(_ s: State, _ c: Cov3) throws -> Cov3 {
    var sC = s.cValue
    var cC = c.cValue
    var out = rm_conjunction_cov3()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_cov_rtn_to_inertial(&sC, &cC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Cov3(c: out)
}

/// covRtnToInertial
public func covRtnToInertial(_ s: StateF32, _ c: Cov3F32) throws -> Cov3F32 {
    var sC = s.cValue
    var cC = c.cValue
    var out = rm_conjunction_cov3_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_cov_rtn_to_inertial_f32(&sC, &cC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Cov3F32(c: out)
}

/// RTN covariance in L^2.
public func covInertialToRtn(_ s: State, _ c: Cov3) throws -> Cov3 {
    var sC = s.cValue
    var cC = c.cValue
    var out = rm_conjunction_cov3()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_cov_inertial_to_rtn(&sC, &cC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Cov3(c: out)
}

/// covInertialToRtn
public func covInertialToRtn(_ s: StateF32, _ c: Cov3F32) throws -> Cov3F32 {
    var sC = s.cValue
    var cC = c.cValue
    var out = rm_conjunction_cov3_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_cov_inertial_to_rtn_f32(&sC, &cC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Cov3F32(c: out)
}

/// Encounter plane offsets and covariance in L and L^2.
public func encounterPlane(_ s1: State, _ s2: State, _ c1: Cov3, _ c2: Cov3) throws -> Encounter {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var c1C = c1.cValue
    var c2C = c2.cValue
    var out = rm_conjunction_encounter()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_plane(&s1C, &s2C, &c1C, &c2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Encounter(c: out)
}

/// encounterPlane
public func encounterPlane(_ s1: StateF32, _ s2: StateF32, _ c1: Cov3F32, _ c2: Cov3F32) throws -> EncounterF32 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var c1C = c1.cValue
    var c2C = c2.cValue
    var out = rm_conjunction_encounter_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_plane_f32(&s1C, &s2C, &c1C, &c2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return EncounterF32(c: out)
}

/// Principal variances in L^2 and angle in radians.
public func principal2d(_ sxx: Double, _ sxy: Double, _ syy: Double) throws -> Principal2 {
    var out = rm_conjunction_principal2()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_principal_2d(sxx, sxy, syy, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Principal2(c: out)
}

/// principal2d
public func principal2d(_ sxx: Float, _ sxy: Float, _ syy: Float) throws -> Principal2F32 {
    var out = rm_conjunction_principal2_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_principal_2d_f32(sxx, sxy, syy, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Principal2F32(c: out)
}

/// Squared Mahalanobis distance, dimensionless.
public func mahalanobis2d(_ e: Encounter) throws -> Double {
    var eC = e.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_2d(&eC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// mahalanobis2d
public func mahalanobis2d(_ e: EncounterF32) throws -> Float {
    var eC = e.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_2d_f32(&eC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Small-radius probability, dimensionless.
public func pcSmallRadius(_ e: Encounter, _ r: Double) throws -> Double {
    var eC = e.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// pcSmallRadius
public func pcSmallRadius(_ e: EncounterF32, _ r: Float) throws -> Float {
    var eC = e.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Normal probability of an interval, dimensionless.
public func normalInterval(_ lo: Double, _ hi: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_interval(lo, hi, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// normalInterval
public func normalInterval(_ lo: Float, _ hi: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_interval_f32(lo, hi, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Normal probability of a centred interval, dimensionless.
public func normalCentred(_ centre: Double, _ half: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_centred(centre, half, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// normalCentred
public func normalCentred(_ centre: Float, _ half: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_centred_f32(centre, half, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Foster collision probability, dimensionless.
public func pcFoster(_ e: Encounter, _ r: Double) throws -> Double {
    var eC = e.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_foster(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// pcFoster
public func pcFoster(_ e: EncounterF32, _ r: Float) throws -> Float {
    var eC = e.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_foster_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Chan collision probability, dimensionless.
public func pcChan(_ e: Encounter, _ r: Double) throws -> Double {
    var eC = e.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_chan(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// pcChan
public func pcChan(_ e: EncounterF32, _ r: Float) throws -> Float {
    var eC = e.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_chan_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Equal-area square collision probability, dimensionless.
public func pcEqualAreaSquare(_ e: Encounter, _ r: Double) throws -> Double {
    var eC = e.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_equal_area_square(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// pcEqualAreaSquare
public func pcEqualAreaSquare(_ e: EncounterF32, _ r: Float) throws -> Float {
    var eC = e.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_equal_area_square_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Maximum probability and scale, dimensionless.
public func pcMaxSmallRadius(_ e: Encounter, _ r: Double) throws -> PcMax {
    var eC = e.cValue
    var out = rm_conjunction_pc_max()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_small_radius(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PcMax(c: out)
}

/// pcMaxSmallRadius
public func pcMaxSmallRadius(_ e: EncounterF32, _ r: Float) throws -> PcMaxF32 {
    var eC = e.cValue
    var out = rm_conjunction_pc_max_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_small_radius_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PcMaxF32(c: out)
}

/// Apsis gap in L.
public func apsisGap(_ a1: Double, _ e1: Double, _ a2: Double, _ e2: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_apsis_gap(a1, e1, a2, e2, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// apsisGap
public func apsisGap(_ a1: Float, _ e1: Float, _ a2: Float, _ e2: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_apsis_gap_f32(a1, e1, a2, e2, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Encounter duration in t.
public func encounterDuration(_ miss: Double, _ speed: Double, _ d: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_duration(miss, speed, d, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// encounterDuration
public func encounterDuration(_ miss: Float, _ speed: Float, _ d: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_duration_f32(miss, speed, d, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Smallest and largest probability over rotations, dimensionless.
public func pcOrientationBounds(_ e: Encounter, _ r: Double) throws -> Pair {
    var eC = e.cValue
    var out = rm_conjunction_pair()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_orientation_bounds(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Pair(c: out)
}

/// pcOrientationBounds
public func pcOrientationBounds(_ e: EncounterF32, _ r: Float) throws -> PairF32 {
    var eC = e.cValue
    var out = rm_conjunction_pair_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_orientation_bounds_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PairF32(c: out)
}

/// Maximum probability and scale with the major axis, dimensionless.
public func pcMaxMajorAxis(_ e: Encounter, _ r: Double) throws -> PcMax {
    var eC = e.cValue
    var out = rm_conjunction_pc_max()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_major_axis(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PcMax(c: out)
}

/// pcMaxMajorAxis
public func pcMaxMajorAxis(_ e: EncounterF32, _ r: Float) throws -> PcMaxF32 {
    var eC = e.cValue
    var out = rm_conjunction_pc_max_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_major_axis_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PcMaxF32(c: out)
}

/// Maximum probability and scale over orientation, dimensionless.
public func pcMaxOrientationScale(_ e: Encounter, _ r: Double) throws -> PcMax {
    var eC = e.cValue
    var out = rm_conjunction_pc_max()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_orientation_scale(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PcMax(c: out)
}

/// pcMaxOrientationScale
public func pcMaxOrientationScale(_ e: EncounterF32, _ r: Float) throws -> PcMaxF32 {
    var eC = e.cValue
    var out = rm_conjunction_pc_max_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_orientation_scale_f32(&eC, r, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PcMaxF32(c: out)
}

/// Scaled small-radius probability, dimensionless.
public func pcSmallRadiusScaled(_ e: Encounter, _ r: Double, _ k: Double) throws -> Double {
    var eC = e.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_scaled(&eC, r, k, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// pcSmallRadiusScaled
public func pcSmallRadiusScaled(_ e: EncounterF32, _ r: Float, _ k: Float) throws -> Float {
    var eC = e.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_scaled_f32(&eC, r, k, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Dilution scales at a probability threshold, dimensionless.
public func pcDilutionScales(_ e: Encounter, _ r: Double, _ threshold: Double) throws -> Pair {
    var eC = e.cValue
    var out = rm_conjunction_pair()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_dilution_scales(&eC, r, threshold, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Pair(c: out)
}

/// pcDilutionScales
public func pcDilutionScales(_ e: EncounterF32, _ r: Float, _ threshold: Float) throws -> PairF32 {
    var eC = e.cValue
    var out = rm_conjunction_pair_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_dilution_scales_f32(&eC, r, threshold, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PairF32(c: out)
}

/// Normal upper tail probability, dimensionless.
public func normalUpperTail(_ x: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_tail(x, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// normalUpperTail
public func normalUpperTail(_ x: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_tail_f32(x, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Normal upper quantile, dimensionless.
public func normalUpperQuantile(_ q: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_quantile(q, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// normalUpperQuantile
public func normalUpperQuantile(_ q: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_quantile_f32(q, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Normal quantile, dimensionless.
public func normalQuantile(_ p: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_quantile(p, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// normalQuantile
public func normalQuantile(_ p: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_quantile_f32(p, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Entry and exit times in t.
public func ellipsoidEntryExit(_ dr: Vec3, _ dv: Vec3, _ axes: Vec3) throws -> Pair {
    var drC = dr.cValue
    var dvC = dv.cValue
    var axesC = axes.cValue
    var out = rm_conjunction_pair()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_ellipsoid_entry_exit(&drC, &dvC, &axesC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Pair(c: out)
}

/// ellipsoidEntryExit
public func ellipsoidEntryExit(_ dr: Vec3F32, _ dv: Vec3F32, _ axes: Vec3F32) throws -> PairF32 {
    var drC = dr.cValue
    var dvC = dv.cValue
    var axesC = axes.cValue
    var out = rm_conjunction_pair_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_ellipsoid_entry_exit_f32(&drC, &dvC, &axesC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return PairF32(c: out)
}

/// Duration inside the ellipsoid in t.
public func ellipsoidDuration(_ dr: Vec3, _ dv: Vec3, _ axes: Vec3) throws -> Double {
    var drC = dr.cValue
    var dvC = dv.cValue
    var axesC = axes.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_ellipsoid_duration(&drC, &dvC, &axesC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// ellipsoidDuration
public func ellipsoidDuration(_ dr: Vec3F32, _ dv: Vec3F32, _ axes: Vec3F32) throws -> Float {
    var drC = dr.cValue
    var dvC = dv.cValue
    var axesC = axes.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_ellipsoid_duration_f32(&drC, &dvC, &axesC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Encounter plane offsets and covariance from RTN covariances in L and L^2.
public func encounterPlaneRtn(_ s1: State, _ s2: State, _ c1Rtn: Cov3, _ c2Rtn: Cov3) throws -> Encounter {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var c1RtnC = c1Rtn.cValue
    var c2RtnC = c2Rtn.cValue
    var out = rm_conjunction_encounter()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_plane_rtn(&s1C, &s2C, &c1RtnC, &c2RtnC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Encounter(c: out)
}

/// encounterPlaneRtn
public func encounterPlaneRtn(_ s1: StateF32, _ s2: StateF32, _ c1Rtn: Cov3F32, _ c2Rtn: Cov3F32) throws -> EncounterF32 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var c1RtnC = c1Rtn.cValue
    var c2RtnC = c2Rtn.cValue
    var out = rm_conjunction_encounter_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_plane_rtn_f32(&s1C, &s2C, &c1RtnC, &c2RtnC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return EncounterF32(c: out)
}

/// Relative state on RTN axes in L and L/t.
public func relativeStateRtn(_ s1: State, _ s2: State) throws -> State {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_state()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_relative_state_rtn(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return State(c: out)
}

/// relativeStateRtn
public func relativeStateRtn(_ s1: StateF32, _ s2: StateF32) throws -> StateF32 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_state_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_relative_state_rtn_f32(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return StateF32(c: out)
}

/// Miss vector on RTN axes in L.
public func missVectorRtn(_ s1: State, _ s2: State) throws -> Vec3 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_vec3()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_miss_vector_rtn(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Vec3(c: out)
}

/// missVectorRtn
public func missVectorRtn(_ s1: StateF32, _ s2: StateF32) throws -> Vec3F32 {
    var s1C = s1.cValue
    var s2C = s2.cValue
    var out = rm_conjunction_vec3_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_miss_vector_rtn_f32(&s1C, &s2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return Vec3F32(c: out)
}

/// Distance in standard deviations between two states with covariances, dimensionless.
public func mahalanobis3d(_ r1: Vec3, _ r2: Vec3, _ c1: Cov3, _ c2: Cov3) throws -> Double {
    var r1C = r1.cValue
    var r2C = r2.cValue
    var c1C = c1.cValue
    var c2C = c2.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_3d(&r1C, &r2C, &c1C, &c2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// mahalanobis3d
public func mahalanobis3d(_ r1: Vec3F32, _ r2: Vec3F32, _ c1: Cov3F32, _ c2: Cov3F32) throws -> Float {
    var r1C = r1.cValue
    var r2C = r2.cValue
    var c1C = c1.cValue
    var c2C = c2.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_3d_f32(&r1C, &r2C, &c1C, &c2C, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Distance in standard deviations for one miss vector and one combined covariance, dimensionless.
public func mahalanobis3dCombined(_ r: Vec3, _ c: Cov3) throws -> Double {
    var rC = r.cValue
    var cC = c.cValue
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_3d_combined(&rC, &cC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// mahalanobis3dCombined
public func mahalanobis3dCombined(_ r: Vec3F32, _ c: Cov3F32) throws -> Float {
    var rC = r.cValue
    var cC = c.cValue
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_3d_combined_f32(&rC, &cC, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// Chance that a three-dimensional normal error is at least d standard deviations long, dimensionless.
public func mahalanobis3dTail(_ d: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_3d_tail(d, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// mahalanobis3dTail
public func mahalanobis3dTail(_ d: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_mahalanobis_3d_tail_f32(d, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return out
}

/// pcFoster
public func pcFoster(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredOut {
    var eC = e.cValue
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_foster_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// pcFoster
public func pcFoster(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredOutF32 {
    var eC = e.cValue
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_foster_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// pcChan
public func pcChan(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredOut {
    var eC = e.cValue
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_chan_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// pcChan
public func pcChan(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredOutF32 {
    var eC = e.cValue
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_chan_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// pcSmallRadius
public func pcSmallRadius(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredOut {
    var eC = e.cValue
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// pcSmallRadius
public func pcSmallRadius(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredOutF32 {
    var eC = e.cValue
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// principal2d
public func principal2d(_ sxx: Measured, _ sxy: Measured, _ syy: Measured) throws -> MeasuredPrincipal2Out {
    var out = rm_measured_principal2_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_principal_2d_u(sxx.cValue, sxy.cValue, syy.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPrincipal2Out(c: out)
}

/// principal2d
public func principal2d(_ sxx: MeasuredF32, _ sxy: MeasuredF32, _ syy: MeasuredF32) throws -> MeasuredPrincipal2OutF32 {
    var out = rm_measured_principal2_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_principal_2d_f32_u(sxx.cValue, sxy.cValue, syy.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPrincipal2OutF32(c: out)
}

/// normalInterval
public func normalInterval(_ lo: Measured, _ hi: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_interval_u(lo.cValue, hi.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// normalInterval
public func normalInterval(_ lo: MeasuredF32, _ hi: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_interval_f32_u(lo.cValue, hi.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// normalCentred
public func normalCentred(_ centre: Measured, _ half: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_centred_u(centre.cValue, half.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// normalCentred
public func normalCentred(_ centre: MeasuredF32, _ half: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_centred_f32_u(centre.cValue, half.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// normalUpperTail
public func normalUpperTail(_ x: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_tail_u(x.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// normalUpperTail
public func normalUpperTail(_ x: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_tail_f32_u(x.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// normalUpperQuantile
public func normalUpperQuantile(_ q: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_quantile_u(q.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// normalUpperQuantile
public func normalUpperQuantile(_ q: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_upper_quantile_f32_u(q.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// normalQuantile
public func normalQuantile(_ p: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_quantile_u(p.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// normalQuantile
public func normalQuantile(_ p: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_normal_quantile_f32_u(p.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// apsisGap
public func apsisGap(_ a1: Measured, _ e1: Measured, _ a2: Measured, _ e2: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_apsis_gap_u(a1.cValue, e1.cValue, a2.cValue, e2.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// apsisGap
public func apsisGap(_ a1: MeasuredF32, _ e1: MeasuredF32, _ a2: MeasuredF32, _ e2: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_apsis_gap_f32_u(a1.cValue, e1.cValue, a2.cValue, e2.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// encounterDuration
public func encounterDuration(_ miss: Measured, _ speed: Measured, _ d: Measured) throws -> MeasuredOut {
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_duration_u(miss.cValue, speed.cValue, d.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// encounterDuration
public func encounterDuration(_ miss: MeasuredF32, _ speed: MeasuredF32, _ d: MeasuredF32) throws -> MeasuredOutF32 {
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_encounter_duration_f32_u(miss.cValue, speed.cValue, d.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// pcMaxSmallRadius
public func pcMaxSmallRadius(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredPcMaxOut {
    var eC = e.cValue
    var out = rm_measured_pc_max_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_small_radius_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPcMaxOut(c: out)
}

/// pcMaxSmallRadius
public func pcMaxSmallRadius(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredPcMaxOutF32 {
    var eC = e.cValue
    var out = rm_measured_pc_max_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_small_radius_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPcMaxOutF32(c: out)
}

/// pcMaxMajorAxis
public func pcMaxMajorAxis(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredPcMaxOut {
    var eC = e.cValue
    var out = rm_measured_pc_max_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_major_axis_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPcMaxOut(c: out)
}

/// pcMaxMajorAxis
public func pcMaxMajorAxis(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredPcMaxOutF32 {
    var eC = e.cValue
    var out = rm_measured_pc_max_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_major_axis_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPcMaxOutF32(c: out)
}

/// pcMaxOrientationScale
public func pcMaxOrientationScale(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredPcMaxOut {
    var eC = e.cValue
    var out = rm_measured_pc_max_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_orientation_scale_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPcMaxOut(c: out)
}

/// pcMaxOrientationScale
public func pcMaxOrientationScale(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredPcMaxOutF32 {
    var eC = e.cValue
    var out = rm_measured_pc_max_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_max_orientation_scale_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPcMaxOutF32(c: out)
}

/// pcOrientationBounds
public func pcOrientationBounds(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredPairOut {
    var eC = e.cValue
    var out = rm_measured_pair_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_orientation_bounds_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPairOut(c: out)
}

/// pcOrientationBounds
public func pcOrientationBounds(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredPairOutF32 {
    var eC = e.cValue
    var out = rm_measured_pair_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_orientation_bounds_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPairOutF32(c: out)
}

/// pcSmallRadiusScaled
public func pcSmallRadiusScaled(_ e: MeasuredEncounter, _ r: Measured, _ k: Measured) throws -> MeasuredOut {
    var eC = e.cValue
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_scaled_u(&eC, r.cValue, k.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// pcSmallRadiusScaled
public func pcSmallRadiusScaled(_ e: MeasuredEncounterF32, _ r: MeasuredF32, _ k: MeasuredF32) throws -> MeasuredOutF32 {
    var eC = e.cValue
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_small_radius_scaled_f32_u(&eC, r.cValue, k.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}

/// pcDilutionScales
public func pcDilutionScales(_ e: MeasuredEncounter, _ r: Measured, _ threshold: Measured) throws -> MeasuredPairOut {
    var eC = e.cValue
    var out = rm_measured_pair_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_dilution_scales_u(&eC, r.cValue, threshold.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPairOut(c: out)
}

/// pcDilutionScales
public func pcDilutionScales(_ e: MeasuredEncounterF32, _ r: MeasuredF32, _ threshold: MeasuredF32) throws -> MeasuredPairOutF32 {
    var eC = e.cValue
    var out = rm_measured_pair_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_dilution_scales_f32_u(&eC, r.cValue, threshold.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredPairOutF32(c: out)
}

/// pcEqualAreaSquare
public func pcEqualAreaSquare(_ e: MeasuredEncounter, _ r: Measured) throws -> MeasuredOut {
    var eC = e.cValue
    var out = rm_measured_out()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_equal_area_square_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOut(c: out)
}

/// pcEqualAreaSquare
public func pcEqualAreaSquare(_ e: MeasuredEncounterF32, _ r: MeasuredF32) throws -> MeasuredOutF32 {
    var eC = e.cValue
    var out = rm_measured_out_f32()
    var detail = rm_conjunction_error_detail()
    let status = rm_conjunction_pc_equal_area_square_f32_u(&eC, r.cValue, &out, &detail)
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MeasuredOutF32(c: out)
}


/// Estimate the collision probability with the given normal samples.
public func pcMonteCarlo(
    _ relative: State, covariance: [Double], r: Double, normals: [Double], alpha: Double
) throws -> MonteCarlo {
    var rel = relative.cValue
    var out = rm_conjunction_monte_carlo()
    var detail = rm_conjunction_error_detail()
    let status = covariance.withUnsafeBufferPointer { cov in
        normals.withUnsafeBufferPointer { nor in
            rm_conjunction_pc_monte_carlo(
                &rel, cov.baseAddress, r, nor.baseAddress, UInt64(nor.count), alpha, &out,
                &detail)
        }
    }
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MonteCarlo(c: out)
}


/// Estimate the collision probability with the given normal samples.
public func pcMonteCarlo(
    _ relative: StateF32, covariance: [Float], r: Float, normals: [Float], alpha: Float
) throws -> MonteCarloF32 {
    var rel = relative.cValue
    var out = rm_conjunction_monte_carlo_f32()
    var detail = rm_conjunction_error_detail()
    let status = covariance.withUnsafeBufferPointer { cov in
        normals.withUnsafeBufferPointer { nor in
            rm_conjunction_pc_monte_carlo_f32(
                &rel, cov.baseAddress, r, nor.baseAddress, UInt64(nor.count), alpha, &out,
                &detail)
        }
    }
    if status != 0 { throw ConjunctionError(status: status, detail: detail) }
    return MonteCarloF32(c: out)
}
