// DO NOT EDIT: written by python3 -I tools/gen_kotlin.py from the Java sources.
// A change goes in the generator or in the Java package.

@file:Suppress("unused")

package com.ricemath.conjunction.kotlin

/**
 * Native approach value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Approach
 */
typealias Approach = com.ricemath.conjunction.Approach

/**
 * Native approach_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.ApproachF32
 */
typealias ApproachF32 = com.ricemath.conjunction.ApproachF32

/**
 * A native failure with all fields of the caller owned C error detail. Numeric fields are valid only when the corresponding bit in #set() is present. Unsigned 64 bit fields preserve their raw bits in Java longs.
 *
 * @see com.ricemath.conjunction.ConjunctionException
 */
typealias ConjunctionException = com.ricemath.conjunction.ConjunctionException

/**
 * Native cov3 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Cov3
 */
typealias Cov3 = com.ricemath.conjunction.Cov3

/**
 * Native cov3_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Cov3F32
 */
typealias Cov3F32 = com.ricemath.conjunction.Cov3F32

/**
 * Native encounter value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Encounter
 */
typealias Encounter = com.ricemath.conjunction.Encounter

/**
 * Native encounter_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.EncounterF32
 */
typealias EncounterF32 = com.ricemath.conjunction.EncounterF32

/**
 * Native frame value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Frame
 */
typealias Frame = com.ricemath.conjunction.Frame

/**
 * Native frame_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.FrameF32
 */
typealias FrameF32 = com.ricemath.conjunction.FrameF32

/**
 * A measured input: a value and its standard deviation, in the units of the input.
 *
 * @see com.ricemath.conjunction.Measured
 */
typealias Measured = com.ricemath.conjunction.Measured

/**
 * Monte Carlo collision count and probability bounds. Probabilities are unitless.
 *
 * @see com.ricemath.conjunction.MonteCarlo
 */
typealias MonteCarlo = com.ricemath.conjunction.MonteCarlo

/**
 * Single precision Monte Carlo collision count and probability bounds. Probabilities are unitless.
 *
 * @see com.ricemath.conjunction.MonteCarloF32
 */
typealias MonteCarloF32 = com.ricemath.conjunction.MonteCarloF32

/**
 * Native pair value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Pair
 */
typealias Pair = com.ricemath.conjunction.Pair

/**
 * Native pair_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.PairF32
 */
typealias PairF32 = com.ricemath.conjunction.PairF32

/**
 * Native pc_max value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.PcMax
 */
typealias PcMax = com.ricemath.conjunction.PcMax

/**
 * Native pc_max_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.PcMaxF32
 */
typealias PcMaxF32 = com.ricemath.conjunction.PcMaxF32

/**
 * Native principal2 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Principal2
 */
typealias Principal2 = com.ricemath.conjunction.Principal2

/**
 * Native principal2_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Principal2F32
 */
typealias Principal2F32 = com.ricemath.conjunction.Principal2F32

/**
 * Native state value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.State
 */
typealias State = com.ricemath.conjunction.State

/**
 * Native state_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.StateF32
 */
typealias StateF32 = com.ricemath.conjunction.StateF32

/**
 * A lower and an upper bound, each with its uncertainty.
 *
 * @see com.ricemath.conjunction.UncertainPair
 */
typealias UncertainPair = com.ricemath.conjunction.UncertainPair

/**
 * Maximum Pc and scale, each with its uncertainty.
 *
 * @see com.ricemath.conjunction.UncertainPcMax
 */
typealias UncertainPcMax = com.ricemath.conjunction.UncertainPcMax

/**
 * Principal form of a 2D covariance, each field with its uncertainty.
 *
 * @see com.ricemath.conjunction.UncertainPrincipal2
 */
typealias UncertainPrincipal2 = com.ricemath.conjunction.UncertainPrincipal2

/**
 * An output with its uncertainty, gradient and warnings. An unavailable output has a reason, and reads of its value, standard deviation and gradient throw the binding exception.
 *
 * @see com.ricemath.conjunction.UncertainResult
 */
typealias UncertainResult = com.ricemath.conjunction.UncertainResult

/**
 * Native vec3 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Vec3
 */
typealias Vec3 = com.ricemath.conjunction.Vec3

/**
 * Native vec3_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 *
 * @see com.ricemath.conjunction.Vec3F32
 */
typealias Vec3F32 = com.ricemath.conjunction.Vec3F32

/**
 * The kind of a conjunction error.
 */
typealias ErrorKind = com.ricemath.conjunction.ConjunctionException.Kind

/**
 * A warning about one input of an uncertain result.
 */
typealias Warning = com.ricemath.conjunction.UncertainResult.Warning

/**
 * Makes a Approach with named arguments.
 *
 * @param t the t component
 * @param miss the miss component
 * @param speed the speed component
 */
fun approach(t: Double, miss: Double, speed: Double): Approach = Approach(t, miss, speed)

/**
 * Makes a ApproachF32 with named arguments.
 *
 * @param t the t component
 * @param miss the miss component
 * @param speed the speed component
 */
fun approachF32(t: Float, miss: Float, speed: Float): ApproachF32 = ApproachF32(t, miss, speed)

/**
 * Makes a Cov3 with named arguments.
 *
 * @param xx the xx component
 * @param xy the xy component
 * @param xz the xz component
 * @param yy the yy component
 * @param yz the yz component
 * @param zz the zz component
 */
fun cov3(xx: Double, xy: Double = 0.0, xz: Double = 0.0, yy: Double, yz: Double = 0.0, zz: Double): Cov3 = Cov3(xx, xy, xz, yy, yz, zz)

/**
 * Makes a Cov3F32 with named arguments.
 *
 * @param xx the xx component
 * @param xy the xy component
 * @param xz the xz component
 * @param yy the yy component
 * @param yz the yz component
 * @param zz the zz component
 */
fun cov3F32(xx: Float, xy: Float = 0.0f, xz: Float = 0.0f, yy: Float, yz: Float = 0.0f, zz: Float): Cov3F32 = Cov3F32(xx, xy, xz, yy, yz, zz)

/**
 * Makes a Encounter with named arguments.
 *
 * @param xm the xm component
 * @param zm the zm component
 * @param sxx the sxx component
 * @param sxz the sxz component
 * @param szz the szz component
 */
fun encounter(xm: Double, zm: Double, sxx: Double, sxz: Double, szz: Double): Encounter = Encounter(xm, zm, sxx, sxz, szz)

/**
 * Makes a EncounterF32 with named arguments.
 *
 * @param xm the xm component
 * @param zm the zm component
 * @param sxx the sxx component
 * @param sxz the sxz component
 * @param szz the szz component
 */
fun encounterF32(xm: Float, zm: Float, sxx: Float, sxz: Float, szz: Float): EncounterF32 = EncounterF32(xm, zm, sxx, sxz, szz)

/**
 * Makes a Frame with named arguments.
 *
 * @param xX the xX component
 * @param xY the xY component
 * @param xZ the xZ component
 * @param yX the yX component
 * @param yY the yY component
 * @param yZ the yZ component
 * @param zX the zX component
 * @param zY the zY component
 * @param zZ the zZ component
 */
fun frame(xX: Double, xY: Double, xZ: Double, yX: Double, yY: Double, yZ: Double, zX: Double, zY: Double, zZ: Double): Frame = Frame(xX, xY, xZ, yX, yY, yZ, zX, zY, zZ)

/**
 * Makes a FrameF32 with named arguments.
 *
 * @param xX the xX component
 * @param xY the xY component
 * @param xZ the xZ component
 * @param yX the yX component
 * @param yY the yY component
 * @param yZ the yZ component
 * @param zX the zX component
 * @param zY the zY component
 * @param zZ the zZ component
 */
fun frameF32(xX: Float, xY: Float, xZ: Float, yX: Float, yY: Float, yZ: Float, zX: Float, zY: Float, zZ: Float): FrameF32 = FrameF32(xX, xY, xZ, yX, yY, yZ, zX, zY, zZ)

/**
 * Makes a Measured with named arguments.
 *
 * @param value the value
 * @param stdDev the finite nonnegative standard deviation
 */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)

/**
 * Makes a MonteCarlo with named arguments.
 *
 * @param hits the number of strict collisions
 * @param samples the number of six-component draws
 * @param pc the hit count divided by the sample count
 * @param lo the lower confidence bound
 * @param hi the upper confidence bound
 */
fun monteCarlo(hits: Long, samples: Long, pc: Double, lo: Double, hi: Double): MonteCarlo = MonteCarlo(hits, samples, pc, lo, hi)

/**
 * Makes a MonteCarloF32 with named arguments.
 *
 * @param hits the number of strict collisions
 * @param samples the number of six-component draws
 * @param pc the hit count divided by the sample count
 * @param lo the lower confidence bound
 * @param hi the upper confidence bound
 */
fun monteCarloF32(hits: Long, samples: Long, pc: Float, lo: Float, hi: Float): MonteCarloF32 = MonteCarloF32(hits, samples, pc, lo, hi)

/**
 * Makes a Pair with named arguments.
 *
 * @param lo the lo component
 * @param hi the hi component
 */
fun pair(lo: Double, hi: Double): Pair = Pair(lo, hi)

/**
 * Makes a PairF32 with named arguments.
 *
 * @param lo the lo component
 * @param hi the hi component
 */
fun pairF32(lo: Float, hi: Float): PairF32 = PairF32(lo, hi)

/**
 * Makes a PcMax with named arguments.
 *
 * @param pc the pc component
 * @param k the k component
 */
fun pcMax(pc: Double, k: Double): PcMax = PcMax(pc, k)

/**
 * Makes a PcMaxF32 with named arguments.
 *
 * @param pc the pc component
 * @param k the k component
 */
fun pcMaxF32(pc: Float, k: Float): PcMaxF32 = PcMaxF32(pc, k)

/**
 * Makes a Principal2 with named arguments.
 *
 * @param varMajor the varMajor component
 * @param varMinor the varMinor component
 * @param angle the angle component
 */
fun principal2(varMajor: Double, varMinor: Double, angle: Double): Principal2 = Principal2(varMajor, varMinor, angle)

/**
 * Makes a Principal2F32 with named arguments.
 *
 * @param varMajor the varMajor component
 * @param varMinor the varMinor component
 * @param angle the angle component
 */
fun principal2F32(varMajor: Float, varMinor: Float, angle: Float): Principal2F32 = Principal2F32(varMajor, varMinor, angle)

/**
 * Makes a State with named arguments.
 *
 * @param rX the rX component
 * @param rY the rY component
 * @param rZ the rZ component
 * @param vX the vX component
 * @param vY the vY component
 * @param vZ the vZ component
 */
fun state(rX: Double, rY: Double, rZ: Double, vX: Double, vY: Double, vZ: Double): State = State(rX, rY, rZ, vX, vY, vZ)

/**
 * Makes a StateF32 with named arguments.
 *
 * @param rX the rX component
 * @param rY the rY component
 * @param rZ the rZ component
 * @param vX the vX component
 * @param vY the vY component
 * @param vZ the vZ component
 */
fun stateF32(rX: Float, rY: Float, rZ: Float, vX: Float, vY: Float, vZ: Float): StateF32 = StateF32(rX, rY, rZ, vX, vY, vZ)

/**
 * Makes a UncertainResult with named arguments.
 *
 * @param kind the note kind
 * @param input the affected input name
 */
fun uncertainResult(kind: String, input: String): UncertainResult = UncertainResult(kind, input)

/**
 * Makes a Vec3 with named arguments.
 *
 * @param x the x component
 * @param y the y component
 * @param z the z component
 */
fun vec3(x: Double, y: Double, z: Double): Vec3 = Vec3(x, y, z)

/**
 * Makes a Vec3F32 with named arguments.
 *
 * @param x the x component
 * @param y the y component
 * @param z the z component
 */
fun vec3F32(x: Float, y: Float, z: Float): Vec3F32 = Vec3F32(x, y, z)
