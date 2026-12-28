// DO NOT EDIT: written by python3 -I tools/gen_swift.py from the C headers.
// A change goes in the generator or in the headers.

import RiceMathConjunction

struct ReplayError: Error { let name: String }


func replayDouble(_ name: String, _ a: [Double]) throws -> [String: Double] {
    switch name {
    case "closest_approach":
        let o = try closestApproach(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), State(r: SIMD3(Double(a[6]), Double(a[7]), Double(a[8])), v: SIMD3(Double(a[9]), Double(a[10]), Double(a[11]))))
        return ["t": Double(o.t), "miss": Double(o.miss), "speed": Double(o.speed)]
    case "encounter_frame":
        let o = try encounterFrame(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), State(r: SIMD3(Double(a[6]), Double(a[7]), Double(a[8])), v: SIMD3(Double(a[9]), Double(a[10]), Double(a[11]))))
        return ["x_x": Double(o.x.x), "x_y": Double(o.x.y), "x_z": Double(o.x.z), "y_x": Double(o.y.x), "y_y": Double(o.y.y), "y_z": Double(o.y.z), "z_x": Double(o.z.x), "z_y": Double(o.z.y), "z_z": Double(o.z.z)]
    case "rtn_frame":
        let o = try rtnFrame(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))))
        return ["x_x": Double(o.x.x), "x_y": Double(o.x.y), "x_z": Double(o.x.z), "y_x": Double(o.y.x), "y_y": Double(o.y.y), "y_z": Double(o.y.z), "z_x": Double(o.z.x), "z_y": Double(o.z.y), "z_z": Double(o.z.z)]
    case "cov_rtn_to_inertial":
        let o = try covRtnToInertial(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), Cov3(xx: Double(a[6]), xy: Double(a[7]), xz: Double(a[8]), yy: Double(a[9]), yz: Double(a[10]), zz: Double(a[11])))
        return ["xx": Double(o.xx), "xy": Double(o.xy), "xz": Double(o.xz), "yy": Double(o.yy), "yz": Double(o.yz), "zz": Double(o.zz)]
    case "cov_inertial_to_rtn":
        let o = try covInertialToRtn(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), Cov3(xx: Double(a[6]), xy: Double(a[7]), xz: Double(a[8]), yy: Double(a[9]), yz: Double(a[10]), zz: Double(a[11])))
        return ["xx": Double(o.xx), "xy": Double(o.xy), "xz": Double(o.xz), "yy": Double(o.yy), "yz": Double(o.yz), "zz": Double(o.zz)]
    case "encounter_plane":
        let o = try encounterPlane(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), State(r: SIMD3(Double(a[6]), Double(a[7]), Double(a[8])), v: SIMD3(Double(a[9]), Double(a[10]), Double(a[11]))), Cov3(xx: Double(a[12]), xy: Double(a[13]), xz: Double(a[14]), yy: Double(a[15]), yz: Double(a[16]), zz: Double(a[17])), Cov3(xx: Double(a[18]), xy: Double(a[19]), xz: Double(a[20]), yy: Double(a[21]), yz: Double(a[22]), zz: Double(a[23])))
        return ["xm": Double(o.xm), "zm": Double(o.zm), "sxx": Double(o.sxx), "sxz": Double(o.sxz), "szz": Double(o.szz)]
    case "principal_2d":
        let o = try principal2d(Double(a[0]), Double(a[1]), Double(a[2]))
        return ["var_major": Double(o.varMajor), "var_minor": Double(o.varMinor), "angle": Double(o.angle)]
    case "mahalanobis_2d":
        let o = try mahalanobis2d(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])))
        return ["-": Double(o)]
    case "pc_small_radius":
        let o = try pcSmallRadius(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["-": Double(o)]
    case "normal_interval":
        let o = try normalInterval(Double(a[0]), Double(a[1]))
        return ["-": Double(o)]
    case "normal_centred":
        let o = try normalCentred(Double(a[0]), Double(a[1]))
        return ["-": Double(o)]
    case "pc_foster":
        let o = try pcFoster(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["-": Double(o)]
    case "pc_chan":
        let o = try pcChan(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["-": Double(o)]
    case "pc_equal_area_square":
        let o = try pcEqualAreaSquare(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["-": Double(o)]
    case "pc_max_small_radius":
        let o = try pcMaxSmallRadius(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["pc": Double(o.pc), "k": Double(o.k)]
    case "apsis_gap":
        let o = try apsisGap(Double(a[0]), Double(a[1]), Double(a[2]), Double(a[3]))
        return ["-": Double(o)]
    case "encounter_duration":
        let o = try encounterDuration(Double(a[0]), Double(a[1]), Double(a[2]))
        return ["-": Double(o)]
    case "pc_orientation_bounds":
        let o = try pcOrientationBounds(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["lo": Double(o.lo), "hi": Double(o.hi)]
    case "pc_max_major_axis":
        let o = try pcMaxMajorAxis(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["pc": Double(o.pc), "k": Double(o.k)]
    case "pc_max_orientation_scale":
        let o = try pcMaxOrientationScale(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]))
        return ["pc": Double(o.pc), "k": Double(o.k)]
    case "pc_small_radius_scaled":
        let o = try pcSmallRadiusScaled(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]), Double(a[6]))
        return ["-": Double(o)]
    case "pc_dilution_scales":
        let o = try pcDilutionScales(Encounter(xm: Double(a[0]), zm: Double(a[1]), sxx: Double(a[2]), sxz: Double(a[3]), szz: Double(a[4])), Double(a[5]), Double(a[6]))
        return ["lo": Double(o.lo), "hi": Double(o.hi)]
    case "normal_upper_tail":
        let o = try normalUpperTail(Double(a[0]))
        return ["-": Double(o)]
    case "normal_upper_quantile":
        let o = try normalUpperQuantile(Double(a[0]))
        return ["-": Double(o)]
    case "normal_quantile":
        let o = try normalQuantile(Double(a[0]))
        return ["-": Double(o)]
    case "ellipsoid_entry_exit":
        let o = try ellipsoidEntryExit(Vec3(x: Double(a[0]), y: Double(a[1]), z: Double(a[2])), Vec3(x: Double(a[3]), y: Double(a[4]), z: Double(a[5])), Vec3(x: Double(a[6]), y: Double(a[7]), z: Double(a[8])))
        return ["lo": Double(o.lo), "hi": Double(o.hi)]
    case "ellipsoid_duration":
        let o = try ellipsoidDuration(Vec3(x: Double(a[0]), y: Double(a[1]), z: Double(a[2])), Vec3(x: Double(a[3]), y: Double(a[4]), z: Double(a[5])), Vec3(x: Double(a[6]), y: Double(a[7]), z: Double(a[8])))
        return ["-": Double(o)]
    case "encounter_plane_rtn":
        let o = try encounterPlaneRtn(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), State(r: SIMD3(Double(a[6]), Double(a[7]), Double(a[8])), v: SIMD3(Double(a[9]), Double(a[10]), Double(a[11]))), Cov3(xx: Double(a[12]), xy: Double(a[13]), xz: Double(a[14]), yy: Double(a[15]), yz: Double(a[16]), zz: Double(a[17])), Cov3(xx: Double(a[18]), xy: Double(a[19]), xz: Double(a[20]), yy: Double(a[21]), yz: Double(a[22]), zz: Double(a[23])))
        return ["xm": Double(o.xm), "zm": Double(o.zm), "sxx": Double(o.sxx), "sxz": Double(o.sxz), "szz": Double(o.szz)]
    case "relative_state_rtn":
        let o = try relativeStateRtn(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), State(r: SIMD3(Double(a[6]), Double(a[7]), Double(a[8])), v: SIMD3(Double(a[9]), Double(a[10]), Double(a[11]))))
        return ["r_x": Double(o.r.x), "r_y": Double(o.r.y), "r_z": Double(o.r.z), "v_x": Double(o.v.x), "v_y": Double(o.v.y), "v_z": Double(o.v.z)]
    case "miss_vector_rtn":
        let o = try missVectorRtn(State(r: SIMD3(Double(a[0]), Double(a[1]), Double(a[2])), v: SIMD3(Double(a[3]), Double(a[4]), Double(a[5]))), State(r: SIMD3(Double(a[6]), Double(a[7]), Double(a[8])), v: SIMD3(Double(a[9]), Double(a[10]), Double(a[11]))))
        return ["x": Double(o.x), "y": Double(o.y), "z": Double(o.z)]
    case "mahalanobis_3d":
        let o = try mahalanobis3d(Vec3(x: Double(a[0]), y: Double(a[1]), z: Double(a[2])), Vec3(x: Double(a[3]), y: Double(a[4]), z: Double(a[5])), Cov3(xx: Double(a[6]), xy: Double(a[7]), xz: Double(a[8]), yy: Double(a[9]), yz: Double(a[10]), zz: Double(a[11])), Cov3(xx: Double(a[12]), xy: Double(a[13]), xz: Double(a[14]), yy: Double(a[15]), yz: Double(a[16]), zz: Double(a[17])))
        return ["-": Double(o)]
    case "mahalanobis_3d_combined":
        let o = try mahalanobis3dCombined(Vec3(x: Double(a[0]), y: Double(a[1]), z: Double(a[2])), Cov3(xx: Double(a[3]), xy: Double(a[4]), xz: Double(a[5]), yy: Double(a[6]), yz: Double(a[7]), zz: Double(a[8])))
        return ["-": Double(o)]
    case "mahalanobis_3d_tail":
        let o = try mahalanobis3dTail(Double(a[0]))
        return ["-": Double(o)]
    default: throw ReplayError(name: name)
    }
}

func replayFloat(_ name: String, _ a: [Double]) throws -> [String: Double] {
    switch name {
    case "closest_approach":
        let o = try closestApproach(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), StateF32(r: SIMD3(Float(a[6]), Float(a[7]), Float(a[8])), v: SIMD3(Float(a[9]), Float(a[10]), Float(a[11]))))
        return ["t": Double(o.t), "miss": Double(o.miss), "speed": Double(o.speed)]
    case "encounter_frame":
        let o = try encounterFrame(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), StateF32(r: SIMD3(Float(a[6]), Float(a[7]), Float(a[8])), v: SIMD3(Float(a[9]), Float(a[10]), Float(a[11]))))
        return ["x_x": Double(o.x.x), "x_y": Double(o.x.y), "x_z": Double(o.x.z), "y_x": Double(o.y.x), "y_y": Double(o.y.y), "y_z": Double(o.y.z), "z_x": Double(o.z.x), "z_y": Double(o.z.y), "z_z": Double(o.z.z)]
    case "rtn_frame":
        let o = try rtnFrame(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))))
        return ["x_x": Double(o.x.x), "x_y": Double(o.x.y), "x_z": Double(o.x.z), "y_x": Double(o.y.x), "y_y": Double(o.y.y), "y_z": Double(o.y.z), "z_x": Double(o.z.x), "z_y": Double(o.z.y), "z_z": Double(o.z.z)]
    case "cov_rtn_to_inertial":
        let o = try covRtnToInertial(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), Cov3F32(xx: Float(a[6]), xy: Float(a[7]), xz: Float(a[8]), yy: Float(a[9]), yz: Float(a[10]), zz: Float(a[11])))
        return ["xx": Double(o.xx), "xy": Double(o.xy), "xz": Double(o.xz), "yy": Double(o.yy), "yz": Double(o.yz), "zz": Double(o.zz)]
    case "cov_inertial_to_rtn":
        let o = try covInertialToRtn(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), Cov3F32(xx: Float(a[6]), xy: Float(a[7]), xz: Float(a[8]), yy: Float(a[9]), yz: Float(a[10]), zz: Float(a[11])))
        return ["xx": Double(o.xx), "xy": Double(o.xy), "xz": Double(o.xz), "yy": Double(o.yy), "yz": Double(o.yz), "zz": Double(o.zz)]
    case "encounter_plane":
        let o = try encounterPlane(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), StateF32(r: SIMD3(Float(a[6]), Float(a[7]), Float(a[8])), v: SIMD3(Float(a[9]), Float(a[10]), Float(a[11]))), Cov3F32(xx: Float(a[12]), xy: Float(a[13]), xz: Float(a[14]), yy: Float(a[15]), yz: Float(a[16]), zz: Float(a[17])), Cov3F32(xx: Float(a[18]), xy: Float(a[19]), xz: Float(a[20]), yy: Float(a[21]), yz: Float(a[22]), zz: Float(a[23])))
        return ["xm": Double(o.xm), "zm": Double(o.zm), "sxx": Double(o.sxx), "sxz": Double(o.sxz), "szz": Double(o.szz)]
    case "principal_2d":
        let o = try principal2d(Float(a[0]), Float(a[1]), Float(a[2]))
        return ["var_major": Double(o.varMajor), "var_minor": Double(o.varMinor), "angle": Double(o.angle)]
    case "mahalanobis_2d":
        let o = try mahalanobis2d(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])))
        return ["-": Double(o)]
    case "pc_small_radius":
        let o = try pcSmallRadius(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["-": Double(o)]
    case "normal_interval":
        let o = try normalInterval(Float(a[0]), Float(a[1]))
        return ["-": Double(o)]
    case "normal_centred":
        let o = try normalCentred(Float(a[0]), Float(a[1]))
        return ["-": Double(o)]
    case "pc_foster":
        let o = try pcFoster(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["-": Double(o)]
    case "pc_chan":
        let o = try pcChan(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["-": Double(o)]
    case "pc_equal_area_square":
        let o = try pcEqualAreaSquare(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["-": Double(o)]
    case "pc_max_small_radius":
        let o = try pcMaxSmallRadius(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["pc": Double(o.pc), "k": Double(o.k)]
    case "apsis_gap":
        let o = try apsisGap(Float(a[0]), Float(a[1]), Float(a[2]), Float(a[3]))
        return ["-": Double(o)]
    case "encounter_duration":
        let o = try encounterDuration(Float(a[0]), Float(a[1]), Float(a[2]))
        return ["-": Double(o)]
    case "pc_orientation_bounds":
        let o = try pcOrientationBounds(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["lo": Double(o.lo), "hi": Double(o.hi)]
    case "pc_max_major_axis":
        let o = try pcMaxMajorAxis(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["pc": Double(o.pc), "k": Double(o.k)]
    case "pc_max_orientation_scale":
        let o = try pcMaxOrientationScale(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]))
        return ["pc": Double(o.pc), "k": Double(o.k)]
    case "pc_small_radius_scaled":
        let o = try pcSmallRadiusScaled(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]), Float(a[6]))
        return ["-": Double(o)]
    case "pc_dilution_scales":
        let o = try pcDilutionScales(EncounterF32(xm: Float(a[0]), zm: Float(a[1]), sxx: Float(a[2]), sxz: Float(a[3]), szz: Float(a[4])), Float(a[5]), Float(a[6]))
        return ["lo": Double(o.lo), "hi": Double(o.hi)]
    case "normal_upper_tail":
        let o = try normalUpperTail(Float(a[0]))
        return ["-": Double(o)]
    case "normal_upper_quantile":
        let o = try normalUpperQuantile(Float(a[0]))
        return ["-": Double(o)]
    case "normal_quantile":
        let o = try normalQuantile(Float(a[0]))
        return ["-": Double(o)]
    case "ellipsoid_entry_exit":
        let o = try ellipsoidEntryExit(Vec3F32(x: Float(a[0]), y: Float(a[1]), z: Float(a[2])), Vec3F32(x: Float(a[3]), y: Float(a[4]), z: Float(a[5])), Vec3F32(x: Float(a[6]), y: Float(a[7]), z: Float(a[8])))
        return ["lo": Double(o.lo), "hi": Double(o.hi)]
    case "ellipsoid_duration":
        let o = try ellipsoidDuration(Vec3F32(x: Float(a[0]), y: Float(a[1]), z: Float(a[2])), Vec3F32(x: Float(a[3]), y: Float(a[4]), z: Float(a[5])), Vec3F32(x: Float(a[6]), y: Float(a[7]), z: Float(a[8])))
        return ["-": Double(o)]
    case "encounter_plane_rtn":
        let o = try encounterPlaneRtn(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), StateF32(r: SIMD3(Float(a[6]), Float(a[7]), Float(a[8])), v: SIMD3(Float(a[9]), Float(a[10]), Float(a[11]))), Cov3F32(xx: Float(a[12]), xy: Float(a[13]), xz: Float(a[14]), yy: Float(a[15]), yz: Float(a[16]), zz: Float(a[17])), Cov3F32(xx: Float(a[18]), xy: Float(a[19]), xz: Float(a[20]), yy: Float(a[21]), yz: Float(a[22]), zz: Float(a[23])))
        return ["xm": Double(o.xm), "zm": Double(o.zm), "sxx": Double(o.sxx), "sxz": Double(o.sxz), "szz": Double(o.szz)]
    case "relative_state_rtn":
        let o = try relativeStateRtn(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), StateF32(r: SIMD3(Float(a[6]), Float(a[7]), Float(a[8])), v: SIMD3(Float(a[9]), Float(a[10]), Float(a[11]))))
        return ["r_x": Double(o.r.x), "r_y": Double(o.r.y), "r_z": Double(o.r.z), "v_x": Double(o.v.x), "v_y": Double(o.v.y), "v_z": Double(o.v.z)]
    case "miss_vector_rtn":
        let o = try missVectorRtn(StateF32(r: SIMD3(Float(a[0]), Float(a[1]), Float(a[2])), v: SIMD3(Float(a[3]), Float(a[4]), Float(a[5]))), StateF32(r: SIMD3(Float(a[6]), Float(a[7]), Float(a[8])), v: SIMD3(Float(a[9]), Float(a[10]), Float(a[11]))))
        return ["x": Double(o.x), "y": Double(o.y), "z": Double(o.z)]
    case "mahalanobis_3d":
        let o = try mahalanobis3d(Vec3F32(x: Float(a[0]), y: Float(a[1]), z: Float(a[2])), Vec3F32(x: Float(a[3]), y: Float(a[4]), z: Float(a[5])), Cov3F32(xx: Float(a[6]), xy: Float(a[7]), xz: Float(a[8]), yy: Float(a[9]), yz: Float(a[10]), zz: Float(a[11])), Cov3F32(xx: Float(a[12]), xy: Float(a[13]), xz: Float(a[14]), yy: Float(a[15]), yz: Float(a[16]), zz: Float(a[17])))
        return ["-": Double(o)]
    case "mahalanobis_3d_combined":
        let o = try mahalanobis3dCombined(Vec3F32(x: Float(a[0]), y: Float(a[1]), z: Float(a[2])), Cov3F32(xx: Float(a[3]), xy: Float(a[4]), xz: Float(a[5]), yy: Float(a[6]), yz: Float(a[7]), zz: Float(a[8])))
        return ["-": Double(o)]
    case "mahalanobis_3d_tail":
        let o = try mahalanobis3dTail(Float(a[0]))
        return ["-": Double(o)]
    default: throw ReplayError(name: name)
    }
}

func replayMeasured(_ name: String, _ v: [Double], _ s: [Double]) throws -> [String: [Double]] {
    switch name {
    case "pc_foster":
        let o = try pcFoster(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["": [o.value, o.stdDev]]
    case "pc_chan":
        let o = try pcChan(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["": [o.value, o.stdDev]]
    case "pc_small_radius":
        let o = try pcSmallRadius(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["": [o.value, o.stdDev]]
    case "principal_2d":
        let o = try principal2d(Measured(value: v[0], stdDev: s[0]), Measured(value: v[1], stdDev: s[1]), Measured(value: v[2], stdDev: s[2]))
        return ["var_major": [o.varMajor.value, o.varMajor.stdDev], "var_minor": [o.varMinor.value, o.varMinor.stdDev], "angle": [o.angle.value, o.angle.stdDev]]
    case "normal_interval":
        let o = try normalInterval(Measured(value: v[0], stdDev: s[0]), Measured(value: v[1], stdDev: s[1]))
        return ["": [o.value, o.stdDev]]
    case "normal_centred":
        let o = try normalCentred(Measured(value: v[0], stdDev: s[0]), Measured(value: v[1], stdDev: s[1]))
        return ["": [o.value, o.stdDev]]
    case "normal_upper_tail":
        let o = try normalUpperTail(Measured(value: v[0], stdDev: s[0]))
        return ["": [o.value, o.stdDev]]
    case "normal_upper_quantile":
        let o = try normalUpperQuantile(Measured(value: v[0], stdDev: s[0]))
        return ["": [o.value, o.stdDev]]
    case "normal_quantile":
        let o = try normalQuantile(Measured(value: v[0], stdDev: s[0]))
        return ["": [o.value, o.stdDev]]
    case "apsis_gap":
        let o = try apsisGap(Measured(value: v[0], stdDev: s[0]), Measured(value: v[1], stdDev: s[1]), Measured(value: v[2], stdDev: s[2]), Measured(value: v[3], stdDev: s[3]))
        return ["": [o.value, o.stdDev]]
    case "encounter_duration":
        let o = try encounterDuration(Measured(value: v[0], stdDev: s[0]), Measured(value: v[1], stdDev: s[1]), Measured(value: v[2], stdDev: s[2]))
        return ["": [o.value, o.stdDev]]
    case "pc_max_small_radius":
        let o = try pcMaxSmallRadius(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["pc": [o.pc.value, o.pc.stdDev], "k": [o.k.value, o.k.stdDev]]
    case "pc_max_major_axis":
        let o = try pcMaxMajorAxis(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["pc": [o.pc.value, o.pc.stdDev], "k": [o.k.value, o.k.stdDev]]
    case "pc_max_orientation_scale":
        let o = try pcMaxOrientationScale(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["pc": [o.pc.value, o.pc.stdDev], "k": [o.k.value, o.k.stdDev]]
    case "pc_orientation_bounds":
        let o = try pcOrientationBounds(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["lo": [o.lo.value, o.lo.stdDev], "hi": [o.hi.value, o.hi.stdDev]]
    case "pc_small_radius_scaled":
        let o = try pcSmallRadiusScaled(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]), Measured(value: v[6], stdDev: s[6]))
        return ["": [o.value, o.stdDev]]
    case "pc_dilution_scales":
        let o = try pcDilutionScales(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]), Measured(value: v[6], stdDev: s[6]))
        return ["lo": [o.lo.value, o.lo.stdDev], "hi": [o.hi.value, o.hi.stdDev]]
    case "pc_equal_area_square":
        let o = try pcEqualAreaSquare(MeasuredEncounter(xm: Measured(value: v[0], stdDev: s[0]), zm: Measured(value: v[1], stdDev: s[1]), sxx: Measured(value: v[2], stdDev: s[2]), sxz: Measured(value: v[3], stdDev: s[3]), szz: Measured(value: v[4], stdDev: s[4])), Measured(value: v[5], stdDev: s[5]))
        return ["": [o.value, o.stdDev]]
    default: throw ReplayError(name: name)
    }
}
