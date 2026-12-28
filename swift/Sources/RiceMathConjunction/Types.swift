// DO NOT EDIT: written by python3 -I tools/gen_swift.py from the C headers.
// A change goes in the generator or in the headers.

import CRiceMathConjunction

public struct State: Sendable, Equatable {
    public var r: SIMD3<Double>
    public var v: SIMD3<Double>
    public init(r: SIMD3<Double>, v: SIMD3<Double>) {
        self.r = r
        self.v = v
    }
    init(c: rm_conjunction_state) {
        self.r = SIMD3(c.r.0, c.r.1, c.r.2)
        self.v = SIMD3(c.v.0, c.v.1, c.v.2)
    }
    var cValue: rm_conjunction_state {
        var o = rm_conjunction_state()
        o.r = (r.x, r.y, r.z)
        o.v = (v.x, v.y, v.z)
        return o
    }
}

public struct StateF32: Sendable, Equatable {
    public var r: SIMD3<Float>
    public var v: SIMD3<Float>
    public init(r: SIMD3<Float>, v: SIMD3<Float>) {
        self.r = r
        self.v = v
    }
    init(c: rm_conjunction_state_f32) {
        self.r = SIMD3(c.r.0, c.r.1, c.r.2)
        self.v = SIMD3(c.v.0, c.v.1, c.v.2)
    }
    var cValue: rm_conjunction_state_f32 {
        var o = rm_conjunction_state_f32()
        o.r = (r.x, r.y, r.z)
        o.v = (v.x, v.y, v.z)
        return o
    }
}

public struct Cov3: Sendable, Equatable {
    public var xx: Double
    public var xy: Double
    public var xz: Double
    public var yy: Double
    public var yz: Double
    public var zz: Double
    public init(xx: Double, xy: Double, xz: Double, yy: Double, yz: Double, zz: Double) {
        self.xx = xx
        self.xy = xy
        self.xz = xz
        self.yy = yy
        self.yz = yz
        self.zz = zz
    }
    init(c: rm_conjunction_cov3) {
        self.xx = c.xx
        self.xy = c.xy
        self.xz = c.xz
        self.yy = c.yy
        self.yz = c.yz
        self.zz = c.zz
    }
    var cValue: rm_conjunction_cov3 {
        var o = rm_conjunction_cov3()
        o.xx = xx
        o.xy = xy
        o.xz = xz
        o.yy = yy
        o.yz = yz
        o.zz = zz
        return o
    }
}

public struct Cov3F32: Sendable, Equatable {
    public var xx: Float
    public var xy: Float
    public var xz: Float
    public var yy: Float
    public var yz: Float
    public var zz: Float
    public init(xx: Float, xy: Float, xz: Float, yy: Float, yz: Float, zz: Float) {
        self.xx = xx
        self.xy = xy
        self.xz = xz
        self.yy = yy
        self.yz = yz
        self.zz = zz
    }
    init(c: rm_conjunction_cov3_f32) {
        self.xx = c.xx
        self.xy = c.xy
        self.xz = c.xz
        self.yy = c.yy
        self.yz = c.yz
        self.zz = c.zz
    }
    var cValue: rm_conjunction_cov3_f32 {
        var o = rm_conjunction_cov3_f32()
        o.xx = xx
        o.xy = xy
        o.xz = xz
        o.yy = yy
        o.yz = yz
        o.zz = zz
        return o
    }
}

public struct Approach: Sendable, Equatable {
    public var t: Double
    public var miss: Double
    public var speed: Double
    public init(t: Double, miss: Double, speed: Double) {
        self.t = t
        self.miss = miss
        self.speed = speed
    }
    init(c: rm_conjunction_approach) {
        self.t = c.t
        self.miss = c.miss
        self.speed = c.speed
    }
    var cValue: rm_conjunction_approach {
        var o = rm_conjunction_approach()
        o.t = t
        o.miss = miss
        o.speed = speed
        return o
    }
}

public struct ApproachF32: Sendable, Equatable {
    public var t: Float
    public var miss: Float
    public var speed: Float
    public init(t: Float, miss: Float, speed: Float) {
        self.t = t
        self.miss = miss
        self.speed = speed
    }
    init(c: rm_conjunction_approach_f32) {
        self.t = c.t
        self.miss = c.miss
        self.speed = c.speed
    }
    var cValue: rm_conjunction_approach_f32 {
        var o = rm_conjunction_approach_f32()
        o.t = t
        o.miss = miss
        o.speed = speed
        return o
    }
}

public struct Frame: Sendable, Equatable {
    public var x: SIMD3<Double>
    public var y: SIMD3<Double>
    public var z: SIMD3<Double>
    public init(x: SIMD3<Double>, y: SIMD3<Double>, z: SIMD3<Double>) {
        self.x = x
        self.y = y
        self.z = z
    }
    init(c: rm_conjunction_frame) {
        self.x = SIMD3(c.x.0, c.x.1, c.x.2)
        self.y = SIMD3(c.y.0, c.y.1, c.y.2)
        self.z = SIMD3(c.z.0, c.z.1, c.z.2)
    }
    var cValue: rm_conjunction_frame {
        var o = rm_conjunction_frame()
        o.x = (x.x, x.y, x.z)
        o.y = (y.x, y.y, y.z)
        o.z = (z.x, z.y, z.z)
        return o
    }
}

public struct FrameF32: Sendable, Equatable {
    public var x: SIMD3<Float>
    public var y: SIMD3<Float>
    public var z: SIMD3<Float>
    public init(x: SIMD3<Float>, y: SIMD3<Float>, z: SIMD3<Float>) {
        self.x = x
        self.y = y
        self.z = z
    }
    init(c: rm_conjunction_frame_f32) {
        self.x = SIMD3(c.x.0, c.x.1, c.x.2)
        self.y = SIMD3(c.y.0, c.y.1, c.y.2)
        self.z = SIMD3(c.z.0, c.z.1, c.z.2)
    }
    var cValue: rm_conjunction_frame_f32 {
        var o = rm_conjunction_frame_f32()
        o.x = (x.x, x.y, x.z)
        o.y = (y.x, y.y, y.z)
        o.z = (z.x, z.y, z.z)
        return o
    }
}

public struct Encounter: Sendable, Equatable {
    public var xm: Double
    public var zm: Double
    public var sxx: Double
    public var sxz: Double
    public var szz: Double
    public init(xm: Double, zm: Double, sxx: Double, sxz: Double, szz: Double) {
        self.xm = xm
        self.zm = zm
        self.sxx = sxx
        self.sxz = sxz
        self.szz = szz
    }
    init(c: rm_conjunction_encounter) {
        self.xm = c.xm
        self.zm = c.zm
        self.sxx = c.sxx
        self.sxz = c.sxz
        self.szz = c.szz
    }
    var cValue: rm_conjunction_encounter {
        var o = rm_conjunction_encounter()
        o.xm = xm
        o.zm = zm
        o.sxx = sxx
        o.sxz = sxz
        o.szz = szz
        return o
    }
}

public struct EncounterF32: Sendable, Equatable {
    public var xm: Float
    public var zm: Float
    public var sxx: Float
    public var sxz: Float
    public var szz: Float
    public init(xm: Float, zm: Float, sxx: Float, sxz: Float, szz: Float) {
        self.xm = xm
        self.zm = zm
        self.sxx = sxx
        self.sxz = sxz
        self.szz = szz
    }
    init(c: rm_conjunction_encounter_f32) {
        self.xm = c.xm
        self.zm = c.zm
        self.sxx = c.sxx
        self.sxz = c.sxz
        self.szz = c.szz
    }
    var cValue: rm_conjunction_encounter_f32 {
        var o = rm_conjunction_encounter_f32()
        o.xm = xm
        o.zm = zm
        o.sxx = sxx
        o.sxz = sxz
        o.szz = szz
        return o
    }
}

public struct Principal2: Sendable, Equatable {
    public var varMajor: Double
    public var varMinor: Double
    public var angle: Double
    public init(varMajor: Double, varMinor: Double, angle: Double) {
        self.varMajor = varMajor
        self.varMinor = varMinor
        self.angle = angle
    }
    init(c: rm_conjunction_principal2) {
        self.varMajor = c.var_major
        self.varMinor = c.var_minor
        self.angle = c.angle
    }
    var cValue: rm_conjunction_principal2 {
        var o = rm_conjunction_principal2()
        o.var_major = varMajor
        o.var_minor = varMinor
        o.angle = angle
        return o
    }
}

public struct Principal2F32: Sendable, Equatable {
    public var varMajor: Float
    public var varMinor: Float
    public var angle: Float
    public init(varMajor: Float, varMinor: Float, angle: Float) {
        self.varMajor = varMajor
        self.varMinor = varMinor
        self.angle = angle
    }
    init(c: rm_conjunction_principal2_f32) {
        self.varMajor = c.var_major
        self.varMinor = c.var_minor
        self.angle = c.angle
    }
    var cValue: rm_conjunction_principal2_f32 {
        var o = rm_conjunction_principal2_f32()
        o.var_major = varMajor
        o.var_minor = varMinor
        o.angle = angle
        return o
    }
}

public struct PcMax: Sendable, Equatable {
    public var pc: Double
    public var k: Double
    public init(pc: Double, k: Double) {
        self.pc = pc
        self.k = k
    }
    init(c: rm_conjunction_pc_max) {
        self.pc = c.pc
        self.k = c.k
    }
    var cValue: rm_conjunction_pc_max {
        var o = rm_conjunction_pc_max()
        o.pc = pc
        o.k = k
        return o
    }
}

public struct PcMaxF32: Sendable, Equatable {
    public var pc: Float
    public var k: Float
    public init(pc: Float, k: Float) {
        self.pc = pc
        self.k = k
    }
    init(c: rm_conjunction_pc_max_f32) {
        self.pc = c.pc
        self.k = c.k
    }
    var cValue: rm_conjunction_pc_max_f32 {
        var o = rm_conjunction_pc_max_f32()
        o.pc = pc
        o.k = k
        return o
    }
}

public struct Pair: Sendable, Equatable {
    public var lo: Double
    public var hi: Double
    public init(lo: Double, hi: Double) {
        self.lo = lo
        self.hi = hi
    }
    init(c: rm_conjunction_pair) {
        self.lo = c.lo
        self.hi = c.hi
    }
    var cValue: rm_conjunction_pair {
        var o = rm_conjunction_pair()
        o.lo = lo
        o.hi = hi
        return o
    }
}

public struct PairF32: Sendable, Equatable {
    public var lo: Float
    public var hi: Float
    public init(lo: Float, hi: Float) {
        self.lo = lo
        self.hi = hi
    }
    init(c: rm_conjunction_pair_f32) {
        self.lo = c.lo
        self.hi = c.hi
    }
    var cValue: rm_conjunction_pair_f32 {
        var o = rm_conjunction_pair_f32()
        o.lo = lo
        o.hi = hi
        return o
    }
}

public struct Vec3: Sendable, Equatable {
    public var x: Double
    public var y: Double
    public var z: Double
    public init(x: Double, y: Double, z: Double) {
        self.x = x
        self.y = y
        self.z = z
    }
    init(c: rm_conjunction_vec3) {
        self.x = c.x
        self.y = c.y
        self.z = c.z
    }
    var cValue: rm_conjunction_vec3 {
        var o = rm_conjunction_vec3()
        o.x = x
        o.y = y
        o.z = z
        return o
    }
}

public struct Vec3F32: Sendable, Equatable {
    public var x: Float
    public var y: Float
    public var z: Float
    public init(x: Float, y: Float, z: Float) {
        self.x = x
        self.y = y
        self.z = z
    }
    init(c: rm_conjunction_vec3_f32) {
        self.x = c.x
        self.y = c.y
        self.z = c.z
    }
    var cValue: rm_conjunction_vec3_f32 {
        var o = rm_conjunction_vec3_f32()
        o.x = x
        o.y = y
        o.z = z
        return o
    }
}

public struct MonteCarlo: Sendable, Equatable {
    public var hits: UInt64
    public var samples: UInt64
    public var pc: Double
    public var lo: Double
    public var hi: Double
    public init(hits: UInt64, samples: UInt64, pc: Double, lo: Double, hi: Double) {
        self.hits = hits
        self.samples = samples
        self.pc = pc
        self.lo = lo
        self.hi = hi
    }
    init(c: rm_conjunction_monte_carlo) {
        self.hits = c.hits
        self.samples = c.samples
        self.pc = c.pc
        self.lo = c.lo
        self.hi = c.hi
    }
    var cValue: rm_conjunction_monte_carlo {
        var o = rm_conjunction_monte_carlo()
        o.hits = hits
        o.samples = samples
        o.pc = pc
        o.lo = lo
        o.hi = hi
        return o
    }
}

public struct MonteCarloF32: Sendable, Equatable {
    public var hits: UInt64
    public var samples: UInt64
    public var pc: Float
    public var lo: Float
    public var hi: Float
    public init(hits: UInt64, samples: UInt64, pc: Float, lo: Float, hi: Float) {
        self.hits = hits
        self.samples = samples
        self.pc = pc
        self.lo = lo
        self.hi = hi
    }
    init(c: rm_conjunction_monte_carlo_f32) {
        self.hits = c.hits
        self.samples = c.samples
        self.pc = c.pc
        self.lo = c.lo
        self.hi = c.hi
    }
    var cValue: rm_conjunction_monte_carlo_f32 {
        var o = rm_conjunction_monte_carlo_f32()
        o.hits = hits
        o.samples = samples
        o.pc = pc
        o.lo = lo
        o.hi = hi
        return o
    }
}

public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(value: Double, stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    init(c: rm_measured) {
        self.value = c.value
        self.stdDev = c.std_dev
    }
    var cValue: rm_measured {
        var o = rm_measured()
        o.value = value
        o.std_dev = stdDev
        return o
    }
}

public struct MeasuredOut: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public var note: Int32
    public init(value: Double, stdDev: Double = 0, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(c: rm_measured_out) {
        self.value = c.value
        self.stdDev = c.std_dev
        self.note = c.note
    }
    var cValue: rm_measured_out {
        var o = rm_measured_out()
        o.value = value
        o.std_dev = stdDev
        o.note = note
        return o
    }
}

public struct MeasuredF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(value: Float, stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    init(c: rm_measured_f32) {
        self.value = c.value
        self.stdDev = c.std_dev
    }
    var cValue: rm_measured_f32 {
        var o = rm_measured_f32()
        o.value = value
        o.std_dev = stdDev
        return o
    }
}

public struct MeasuredOutF32: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public var note: Int32
    public init(value: Float, stdDev: Float = 0, note: Int32) {
        self.value = value
        self.stdDev = stdDev
        self.note = note
    }
    init(c: rm_measured_out_f32) {
        self.value = c.value
        self.stdDev = c.std_dev
        self.note = c.note
    }
    var cValue: rm_measured_out_f32 {
        var o = rm_measured_out_f32()
        o.value = value
        o.std_dev = stdDev
        o.note = note
        return o
    }
}

public struct MeasuredEncounter: Sendable, Equatable {
    public var xm: Measured
    public var zm: Measured
    public var sxx: Measured
    public var sxz: Measured
    public var szz: Measured
    public init(xm: Measured, zm: Measured, sxx: Measured, sxz: Measured, szz: Measured) {
        self.xm = xm
        self.zm = zm
        self.sxx = sxx
        self.sxz = sxz
        self.szz = szz
    }
    init(c: rm_measured_encounter) {
        self.xm = Measured(c: c.xm)
        self.zm = Measured(c: c.zm)
        self.sxx = Measured(c: c.sxx)
        self.sxz = Measured(c: c.sxz)
        self.szz = Measured(c: c.szz)
    }
    var cValue: rm_measured_encounter {
        var o = rm_measured_encounter()
        o.xm = xm.cValue
        o.zm = zm.cValue
        o.sxx = sxx.cValue
        o.sxz = sxz.cValue
        o.szz = szz.cValue
        return o
    }
}

public struct MeasuredEncounterF32: Sendable, Equatable {
    public var xm: MeasuredF32
    public var zm: MeasuredF32
    public var sxx: MeasuredF32
    public var sxz: MeasuredF32
    public var szz: MeasuredF32
    public init(xm: MeasuredF32, zm: MeasuredF32, sxx: MeasuredF32, sxz: MeasuredF32, szz: MeasuredF32) {
        self.xm = xm
        self.zm = zm
        self.sxx = sxx
        self.sxz = sxz
        self.szz = szz
    }
    init(c: rm_measured_encounter_f32) {
        self.xm = MeasuredF32(c: c.xm)
        self.zm = MeasuredF32(c: c.zm)
        self.sxx = MeasuredF32(c: c.sxx)
        self.sxz = MeasuredF32(c: c.sxz)
        self.szz = MeasuredF32(c: c.szz)
    }
    var cValue: rm_measured_encounter_f32 {
        var o = rm_measured_encounter_f32()
        o.xm = xm.cValue
        o.zm = zm.cValue
        o.sxx = sxx.cValue
        o.sxz = sxz.cValue
        o.szz = szz.cValue
        return o
    }
}

public struct MeasuredPcMaxOut: Sendable, Equatable {
    public var pc: MeasuredOut
    public var k: MeasuredOut
    public init(pc: MeasuredOut, k: MeasuredOut) {
        self.pc = pc
        self.k = k
    }
    init(c: rm_measured_pc_max_out) {
        self.pc = MeasuredOut(c: c.pc)
        self.k = MeasuredOut(c: c.k)
    }
    var cValue: rm_measured_pc_max_out {
        var o = rm_measured_pc_max_out()
        o.pc = pc.cValue
        o.k = k.cValue
        return o
    }
}

public struct MeasuredPcMaxOutF32: Sendable, Equatable {
    public var pc: MeasuredOutF32
    public var k: MeasuredOutF32
    public init(pc: MeasuredOutF32, k: MeasuredOutF32) {
        self.pc = pc
        self.k = k
    }
    init(c: rm_measured_pc_max_out_f32) {
        self.pc = MeasuredOutF32(c: c.pc)
        self.k = MeasuredOutF32(c: c.k)
    }
    var cValue: rm_measured_pc_max_out_f32 {
        var o = rm_measured_pc_max_out_f32()
        o.pc = pc.cValue
        o.k = k.cValue
        return o
    }
}

public struct MeasuredPairOut: Sendable, Equatable {
    public var lo: MeasuredOut
    public var hi: MeasuredOut
    public init(lo: MeasuredOut, hi: MeasuredOut) {
        self.lo = lo
        self.hi = hi
    }
    init(c: rm_measured_pair_out) {
        self.lo = MeasuredOut(c: c.lo)
        self.hi = MeasuredOut(c: c.hi)
    }
    var cValue: rm_measured_pair_out {
        var o = rm_measured_pair_out()
        o.lo = lo.cValue
        o.hi = hi.cValue
        return o
    }
}

public struct MeasuredPairOutF32: Sendable, Equatable {
    public var lo: MeasuredOutF32
    public var hi: MeasuredOutF32
    public init(lo: MeasuredOutF32, hi: MeasuredOutF32) {
        self.lo = lo
        self.hi = hi
    }
    init(c: rm_measured_pair_out_f32) {
        self.lo = MeasuredOutF32(c: c.lo)
        self.hi = MeasuredOutF32(c: c.hi)
    }
    var cValue: rm_measured_pair_out_f32 {
        var o = rm_measured_pair_out_f32()
        o.lo = lo.cValue
        o.hi = hi.cValue
        return o
    }
}

public struct MeasuredPrincipal2Out: Sendable, Equatable {
    public var varMajor: MeasuredOut
    public var varMinor: MeasuredOut
    public var angle: MeasuredOut
    public init(varMajor: MeasuredOut, varMinor: MeasuredOut, angle: MeasuredOut) {
        self.varMajor = varMajor
        self.varMinor = varMinor
        self.angle = angle
    }
    init(c: rm_measured_principal2_out) {
        self.varMajor = MeasuredOut(c: c.var_major)
        self.varMinor = MeasuredOut(c: c.var_minor)
        self.angle = MeasuredOut(c: c.angle)
    }
    var cValue: rm_measured_principal2_out {
        var o = rm_measured_principal2_out()
        o.var_major = varMajor.cValue
        o.var_minor = varMinor.cValue
        o.angle = angle.cValue
        return o
    }
}

public struct MeasuredPrincipal2OutF32: Sendable, Equatable {
    public var varMajor: MeasuredOutF32
    public var varMinor: MeasuredOutF32
    public var angle: MeasuredOutF32
    public init(varMajor: MeasuredOutF32, varMinor: MeasuredOutF32, angle: MeasuredOutF32) {
        self.varMajor = varMajor
        self.varMinor = varMinor
        self.angle = angle
    }
    init(c: rm_measured_principal2_out_f32) {
        self.varMajor = MeasuredOutF32(c: c.var_major)
        self.varMinor = MeasuredOutF32(c: c.var_minor)
        self.angle = MeasuredOutF32(c: c.angle)
    }
    var cValue: rm_measured_principal2_out_f32 {
        var o = rm_measured_principal2_out_f32()
        o.var_major = varMajor.cValue
        o.var_minor = varMinor.cValue
        o.angle = angle.cValue
        return o
    }
}
