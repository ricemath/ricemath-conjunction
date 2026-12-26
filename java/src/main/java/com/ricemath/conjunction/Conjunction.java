package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.invoke.MethodHandle;
import static java.lang.foreign.ValueLayout.*;

/** Spacecraft conjunction functions over the native C library. Each call owns a confined arena.
 * Lengths use one caller chosen unit L, times t, speeds L/t and covariances L squared.
 * Angles are radians. Probabilities and scale factors are unitless.
 */
public final class Conjunction {
    private Conjunction() {}

    private static MethodHandle bind(String name, MemoryLayout... args) {
        return NativeLibrary.bind("rm_conjunction_" + name,
                FunctionDescriptor.of(JAVA_INT, args));
    }

    private static Object invoke(MethodHandle handle, Object... args) {
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error error) {
            throw error;
        } catch (Throwable error) {
            throw new IllegalStateException("Native call failed", error);
        }
    }

    private static void check(int status, MemorySegment detail) {
        if (status != 0) throw new ConjunctionException(detail);
    }
    private static final MethodHandle CLOSEST_APPROACH = bind("closest_approach", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** closest approach.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the Approach result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Approach closestApproach(State s1, State s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(CLOSEST_APPROACH, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return Approach.read(out);
        }
    }
    private static final MethodHandle CLOSEST_APPROACH_F32 = bind("closest_approach_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** closest approach.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the ApproachF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static ApproachF32 closestApproach(StateF32 s1, StateF32 s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(CLOSEST_APPROACH_F32, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return ApproachF32.read(out);
        }
    }
    private static final MethodHandle ENCOUNTER_FRAME = bind("encounter_frame", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** encounter frame.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the Frame result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Frame encounterFrame(State s1, State s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(72, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_FRAME, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return Frame.read(out);
        }
    }
    private static final MethodHandle ENCOUNTER_FRAME_F32 = bind("encounter_frame_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** encounter frame.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the FrameF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static FrameF32 encounterFrame(StateF32 s1, StateF32 s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(36, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_FRAME_F32, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return FrameF32.read(out);
        }
    }
    private static final MethodHandle RTN_FRAME = bind("rtn_frame", ADDRESS, ADDRESS, ADDRESS);

    /** rtn frame.
     * @param s native s input in the units described by this class
     * @return the Frame result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Frame rtnFrame(State s) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(72, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(RTN_FRAME, (s == null ? MemorySegment.NULL : s.pack(arena)), out, detail), detail);
            return Frame.read(out);
        }
    }
    private static final MethodHandle RTN_FRAME_F32 = bind("rtn_frame_f32", ADDRESS, ADDRESS, ADDRESS);

    /** rtn frame.
     * @param s native s input in the units described by this class
     * @return the FrameF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static FrameF32 rtnFrame(StateF32 s) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(36, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(RTN_FRAME_F32, (s == null ? MemorySegment.NULL : s.pack(arena)), out, detail), detail);
            return FrameF32.read(out);
        }
    }
    private static final MethodHandle COV_RTN_TO_INERTIAL = bind("cov_rtn_to_inertial", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** cov rtn to inertial.
     * @param s native s input in the units described by this class
     * @param c native c input in the units described by this class
     * @return the Cov3 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Cov3 covRtnToInertial(State s, Cov3 c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(COV_RTN_TO_INERTIAL, (s == null ? MemorySegment.NULL : s.pack(arena)), (c == null ? MemorySegment.NULL : c.pack(arena)), out, detail), detail);
            return Cov3.read(out);
        }
    }
    private static final MethodHandle COV_RTN_TO_INERTIAL_F32 = bind("cov_rtn_to_inertial_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** cov rtn to inertial.
     * @param s native s input in the units described by this class
     * @param c native c input in the units described by this class
     * @return the Cov3F32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Cov3F32 covRtnToInertial(StateF32 s, Cov3F32 c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(COV_RTN_TO_INERTIAL_F32, (s == null ? MemorySegment.NULL : s.pack(arena)), (c == null ? MemorySegment.NULL : c.pack(arena)), out, detail), detail);
            return Cov3F32.read(out);
        }
    }
    private static final MethodHandle COV_INERTIAL_TO_RTN = bind("cov_inertial_to_rtn", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** cov inertial to rtn.
     * @param s native s input in the units described by this class
     * @param c native c input in the units described by this class
     * @return the Cov3 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Cov3 covInertialToRtn(State s, Cov3 c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(COV_INERTIAL_TO_RTN, (s == null ? MemorySegment.NULL : s.pack(arena)), (c == null ? MemorySegment.NULL : c.pack(arena)), out, detail), detail);
            return Cov3.read(out);
        }
    }
    private static final MethodHandle COV_INERTIAL_TO_RTN_F32 = bind("cov_inertial_to_rtn_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** cov inertial to rtn.
     * @param s native s input in the units described by this class
     * @param c native c input in the units described by this class
     * @return the Cov3F32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Cov3F32 covInertialToRtn(StateF32 s, Cov3F32 c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(COV_INERTIAL_TO_RTN_F32, (s == null ? MemorySegment.NULL : s.pack(arena)), (c == null ? MemorySegment.NULL : c.pack(arena)), out, detail), detail);
            return Cov3F32.read(out);
        }
    }
    private static final MethodHandle ENCOUNTER_PLANE = bind("encounter_plane", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** encounter plane.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @param c1 native c1 input in the units described by this class
     * @param c2 native c2 input in the units described by this class
     * @return the Encounter result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Encounter encounterPlane(State s1, State s2, Cov3 c1, Cov3 c2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_PLANE, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), (c1 == null ? MemorySegment.NULL : c1.pack(arena)), (c2 == null ? MemorySegment.NULL : c2.pack(arena)), out, detail), detail);
            return Encounter.read(out);
        }
    }
    private static final MethodHandle ENCOUNTER_PLANE_F32 = bind("encounter_plane_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** encounter plane.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @param c1 native c1 input in the units described by this class
     * @param c2 native c2 input in the units described by this class
     * @return the EncounterF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static EncounterF32 encounterPlane(StateF32 s1, StateF32 s2, Cov3F32 c1, Cov3F32 c2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_PLANE_F32, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), (c1 == null ? MemorySegment.NULL : c1.pack(arena)), (c2 == null ? MemorySegment.NULL : c2.pack(arena)), out, detail), detail);
            return EncounterF32.read(out);
        }
    }
    private static final MethodHandle PRINCIPAL_2D = bind("principal_2d", JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** principal 2d.
     * @param sxx native sxx input in the units described by this class
     * @param sxy native sxy input in the units described by this class
     * @param syy native syy input in the units described by this class
     * @return the Principal2 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Principal2 principal2d(double sxx, double sxy, double syy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PRINCIPAL_2D, sxx, sxy, syy, out, detail), detail);
            return Principal2.read(out);
        }
    }
    private static final MethodHandle PRINCIPAL_2D_F32 = bind("principal_2d_f32", JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** principal 2d.
     * @param sxx native sxx input in the units described by this class
     * @param sxy native sxy input in the units described by this class
     * @param syy native syy input in the units described by this class
     * @return the Principal2F32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Principal2F32 principal2d(float sxx, float sxy, float syy) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PRINCIPAL_2D_F32, sxx, sxy, syy, out, detail), detail);
            return Principal2F32.read(out);
        }
    }
    private static final MethodHandle MAHALANOBIS_2D = bind("mahalanobis_2d", ADDRESS, ADDRESS, ADDRESS);

    /** mahalanobis 2d.
     * @param e native e input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double mahalanobis2d(Encounter e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_2D, (e == null ? MemorySegment.NULL : e.pack(arena)), out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle MAHALANOBIS_2D_F32 = bind("mahalanobis_2d_f32", ADDRESS, ADDRESS, ADDRESS);

    /** mahalanobis 2d.
     * @param e native e input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float mahalanobis2d(EncounterF32 e) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_2D_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_SMALL_RADIUS = bind("pc_small_radius", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc small radius.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double pcSmallRadius(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_SMALL_RADIUS, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle PC_SMALL_RADIUS_F32 = bind("pc_small_radius_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc small radius.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float pcSmallRadius(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_SMALL_RADIUS_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle NORMAL_INTERVAL = bind("normal_interval", JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** normal interval.
     * @param lo native lo input in the units described by this class
     * @param hi native hi input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double normalInterval(double lo, double hi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_INTERVAL, lo, hi, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle NORMAL_INTERVAL_F32 = bind("normal_interval_f32", JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** normal interval.
     * @param lo native lo input in the units described by this class
     * @param hi native hi input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float normalInterval(float lo, float hi) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_INTERVAL_F32, lo, hi, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle NORMAL_CENTRED = bind("normal_centred", JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** normal centred.
     * @param centre native centre input in the units described by this class
     * @param half native half input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double normalCentred(double centre, double half) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_CENTRED, centre, half, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle NORMAL_CENTRED_F32 = bind("normal_centred_f32", JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** normal centred.
     * @param centre native centre input in the units described by this class
     * @param half native half input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float normalCentred(float centre, float half) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_CENTRED_F32, centre, half, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_FOSTER = bind("pc_foster", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc foster.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double pcFoster(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_FOSTER, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle PC_FOSTER_F32 = bind("pc_foster_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc foster.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float pcFoster(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_FOSTER_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_CHAN = bind("pc_chan", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc chan.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double pcChan(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_CHAN, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle PC_CHAN_F32 = bind("pc_chan_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc chan.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float pcChan(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_CHAN_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_EQUAL_AREA_SQUARE = bind("pc_equal_area_square", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc equal area square.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double pcEqualAreaSquare(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_EQUAL_AREA_SQUARE, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle PC_EQUAL_AREA_SQUARE_F32 = bind("pc_equal_area_square_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc equal area square.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float pcEqualAreaSquare(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_EQUAL_AREA_SQUARE_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_MAX_SMALL_RADIUS = bind("pc_max_small_radius", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc max small radius.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PcMax result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PcMax pcMaxSmallRadius(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MAX_SMALL_RADIUS, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PcMax.read(out);
        }
    }
    private static final MethodHandle PC_MAX_SMALL_RADIUS_F32 = bind("pc_max_small_radius_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc max small radius.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PcMaxF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PcMaxF32 pcMaxSmallRadius(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MAX_SMALL_RADIUS_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PcMaxF32.read(out);
        }
    }
    private static final MethodHandle APSIS_GAP = bind("apsis_gap", JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** apsis gap.
     * @param a1 native a1 input in the units described by this class
     * @param e1 native e1 input in the units described by this class
     * @param a2 native a2 input in the units described by this class
     * @param e2 native e2 input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double apsisGap(double a1, double e1, double a2, double e2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(APSIS_GAP, a1, e1, a2, e2, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle APSIS_GAP_F32 = bind("apsis_gap_f32", JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** apsis gap.
     * @param a1 native a1 input in the units described by this class
     * @param e1 native e1 input in the units described by this class
     * @param a2 native a2 input in the units described by this class
     * @param e2 native e2 input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float apsisGap(float a1, float e1, float a2, float e2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(APSIS_GAP_F32, a1, e1, a2, e2, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle ENCOUNTER_DURATION = bind("encounter_duration", JAVA_DOUBLE, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** encounter duration.
     * @param miss native miss input in the units described by this class
     * @param speed native speed input in the units described by this class
     * @param d native d input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double encounterDuration(double miss, double speed, double d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_DURATION, miss, speed, d, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle ENCOUNTER_DURATION_F32 = bind("encounter_duration_f32", JAVA_FLOAT, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** encounter duration.
     * @param miss native miss input in the units described by this class
     * @param speed native speed input in the units described by this class
     * @param d native d input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float encounterDuration(float miss, float speed, float d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_DURATION_F32, miss, speed, d, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_ORIENTATION_BOUNDS = bind("pc_orientation_bounds", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc orientation bounds.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the Pair result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Pair pcOrientationBounds(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_ORIENTATION_BOUNDS, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return Pair.read(out);
        }
    }
    private static final MethodHandle PC_ORIENTATION_BOUNDS_F32 = bind("pc_orientation_bounds_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc orientation bounds.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PairF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PairF32 pcOrientationBounds(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_ORIENTATION_BOUNDS_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PairF32.read(out);
        }
    }
    private static final MethodHandle PC_MAX_MAJOR_AXIS = bind("pc_max_major_axis", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc max major axis.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PcMax result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PcMax pcMaxMajorAxis(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MAX_MAJOR_AXIS, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PcMax.read(out);
        }
    }
    private static final MethodHandle PC_MAX_MAJOR_AXIS_F32 = bind("pc_max_major_axis_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc max major axis.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PcMaxF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PcMaxF32 pcMaxMajorAxis(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MAX_MAJOR_AXIS_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PcMaxF32.read(out);
        }
    }
    private static final MethodHandle PC_MAX_ORIENTATION_SCALE = bind("pc_max_orientation_scale", ADDRESS, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc max orientation scale.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PcMax result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PcMax pcMaxOrientationScale(Encounter e, double r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MAX_ORIENTATION_SCALE, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PcMax.read(out);
        }
    }
    private static final MethodHandle PC_MAX_ORIENTATION_SCALE_F32 = bind("pc_max_orientation_scale_f32", ADDRESS, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc max orientation scale.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @return the PcMaxF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PcMaxF32 pcMaxOrientationScale(EncounterF32 e, float r) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MAX_ORIENTATION_SCALE_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, out, detail), detail);
            return PcMaxF32.read(out);
        }
    }
    private static final MethodHandle PC_SMALL_RADIUS_SCALED = bind("pc_small_radius_scaled", ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc small radius scaled.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @param k native k input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double pcSmallRadiusScaled(Encounter e, double r, double k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_SMALL_RADIUS_SCALED, (e == null ? MemorySegment.NULL : e.pack(arena)), r, k, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle PC_SMALL_RADIUS_SCALED_F32 = bind("pc_small_radius_scaled_f32", ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc small radius scaled.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @param k native k input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float pcSmallRadiusScaled(EncounterF32 e, float r, float k) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_SMALL_RADIUS_SCALED_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, k, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_DILUTION_SCALES = bind("pc_dilution_scales", ADDRESS, JAVA_DOUBLE, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** pc dilution scales.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @param threshold native threshold input in the units described by this class
     * @return the Pair result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Pair pcDilutionScales(Encounter e, double r, double threshold) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_DILUTION_SCALES, (e == null ? MemorySegment.NULL : e.pack(arena)), r, threshold, out, detail), detail);
            return Pair.read(out);
        }
    }
    private static final MethodHandle PC_DILUTION_SCALES_F32 = bind("pc_dilution_scales_f32", ADDRESS, JAVA_FLOAT, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** pc dilution scales.
     * @param e native e input in the units described by this class
     * @param r native r input in the units described by this class
     * @param threshold native threshold input in the units described by this class
     * @return the PairF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PairF32 pcDilutionScales(EncounterF32 e, float r, float threshold) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_DILUTION_SCALES_F32, (e == null ? MemorySegment.NULL : e.pack(arena)), r, threshold, out, detail), detail);
            return PairF32.read(out);
        }
    }
    private static final MethodHandle NORMAL_UPPER_TAIL = bind("normal_upper_tail", JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** normal upper tail.
     * @param x native x input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double normalUpperTail(double x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_UPPER_TAIL, x, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle NORMAL_UPPER_TAIL_F32 = bind("normal_upper_tail_f32", JAVA_FLOAT, ADDRESS, ADDRESS);

    /** normal upper tail.
     * @param x native x input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float normalUpperTail(float x) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_UPPER_TAIL_F32, x, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle NORMAL_UPPER_QUANTILE = bind("normal_upper_quantile", JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** normal upper quantile.
     * @param q native q input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double normalUpperQuantile(double q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_UPPER_QUANTILE, q, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle NORMAL_UPPER_QUANTILE_F32 = bind("normal_upper_quantile_f32", JAVA_FLOAT, ADDRESS, ADDRESS);

    /** normal upper quantile.
     * @param q native q input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float normalUpperQuantile(float q) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_UPPER_QUANTILE_F32, q, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle NORMAL_QUANTILE = bind("normal_quantile", JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** normal quantile.
     * @param p native p input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double normalQuantile(double p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_QUANTILE, p, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle NORMAL_QUANTILE_F32 = bind("normal_quantile_f32", JAVA_FLOAT, ADDRESS, ADDRESS);

    /** normal quantile.
     * @param p native p input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float normalQuantile(float p) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(NORMAL_QUANTILE_F32, p, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle ELLIPSOID_ENTRY_EXIT = bind("ellipsoid_entry_exit", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** ellipsoid entry exit.
     * @param dr native dr input in the units described by this class
     * @param dv native dv input in the units described by this class
     * @param axes native axes input in the units described by this class
     * @return the Pair result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Pair ellipsoidEntryExit(Vec3 dr, Vec3 dv, Vec3 axes) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(16, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ELLIPSOID_ENTRY_EXIT, (dr == null ? MemorySegment.NULL : dr.pack(arena)), (dv == null ? MemorySegment.NULL : dv.pack(arena)), (axes == null ? MemorySegment.NULL : axes.pack(arena)), out, detail), detail);
            return Pair.read(out);
        }
    }
    private static final MethodHandle ELLIPSOID_ENTRY_EXIT_F32 = bind("ellipsoid_entry_exit_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** ellipsoid entry exit.
     * @param dr native dr input in the units described by this class
     * @param dv native dv input in the units described by this class
     * @param axes native axes input in the units described by this class
     * @return the PairF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static PairF32 ellipsoidEntryExit(Vec3F32 dr, Vec3F32 dv, Vec3F32 axes) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ELLIPSOID_ENTRY_EXIT_F32, (dr == null ? MemorySegment.NULL : dr.pack(arena)), (dv == null ? MemorySegment.NULL : dv.pack(arena)), (axes == null ? MemorySegment.NULL : axes.pack(arena)), out, detail), detail);
            return PairF32.read(out);
        }
    }
    private static final MethodHandle ELLIPSOID_DURATION = bind("ellipsoid_duration", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** ellipsoid duration.
     * @param dr native dr input in the units described by this class
     * @param dv native dv input in the units described by this class
     * @param axes native axes input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double ellipsoidDuration(Vec3 dr, Vec3 dv, Vec3 axes) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ELLIPSOID_DURATION, (dr == null ? MemorySegment.NULL : dr.pack(arena)), (dv == null ? MemorySegment.NULL : dv.pack(arena)), (axes == null ? MemorySegment.NULL : axes.pack(arena)), out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle ELLIPSOID_DURATION_F32 = bind("ellipsoid_duration_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** ellipsoid duration.
     * @param dr native dr input in the units described by this class
     * @param dv native dv input in the units described by this class
     * @param axes native axes input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float ellipsoidDuration(Vec3F32 dr, Vec3F32 dv, Vec3F32 axes) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ELLIPSOID_DURATION_F32, (dr == null ? MemorySegment.NULL : dr.pack(arena)), (dv == null ? MemorySegment.NULL : dv.pack(arena)), (axes == null ? MemorySegment.NULL : axes.pack(arena)), out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle PC_MONTE_CARLO = bind("pc_monte_carlo", ADDRESS, ADDRESS, JAVA_DOUBLE, ADDRESS, JAVA_LONG, JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** Monte Carlo collision probability from caller supplied standard normal draws.
     * @param relative the mean relative state at a common epoch
     * @param covariance 36 values, row major, ordered rx ry rz vx vy vz
     * @param r the positive combined radius in L
     * @param normals six independent standard normals for each draw
     * @param alpha the two sided failure probability, strictly between zero and one
     * @return the MonteCarlo result, copied into Java memory
     * @throws IllegalArgumentException if covariance does not hold 36 values
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static MonteCarlo pcMonteCarlo(State relative, double[] covariance, double r, double[] normals, double alpha) {
        if (covariance != null && covariance.length != 36) throw new IllegalArgumentException("covariance needs 36 values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MONTE_CARLO, (relative == null ? MemorySegment.NULL : relative.pack(arena)),
                    (covariance == null ? MemorySegment.NULL : arena.allocateFrom(JAVA_DOUBLE, covariance)), r,
                    (normals == null ? MemorySegment.NULL : arena.allocateFrom(JAVA_DOUBLE, normals)),
                    (normals == null ? 0L : (long) normals.length), alpha, out, detail), detail);
            return MonteCarlo.read(out);
        }
    }
    private static final MethodHandle PC_MONTE_CARLO_F32 = bind("pc_monte_carlo_f32", ADDRESS, ADDRESS, JAVA_FLOAT, ADDRESS, JAVA_LONG, JAVA_FLOAT, ADDRESS, ADDRESS);

    /** Single precision Monte Carlo collision probability from caller supplied standard normal draws.
     * @param relative the mean relative state at a common epoch
     * @param covariance 36 values, row major, ordered rx ry rz vx vy vz
     * @param r the positive combined radius in L
     * @param normals six independent standard normals for each draw
     * @param alpha the two sided failure probability, strictly between zero and one
     * @return the MonteCarloF32 result, copied into Java memory
     * @throws IllegalArgumentException if covariance does not hold 36 values
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static MonteCarloF32 pcMonteCarlo(StateF32 relative, float[] covariance, float r, float[] normals, float alpha) {
        if (covariance != null && covariance.length != 36) throw new IllegalArgumentException("covariance needs 36 values");
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(28, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(PC_MONTE_CARLO_F32, (relative == null ? MemorySegment.NULL : relative.pack(arena)),
                    (covariance == null ? MemorySegment.NULL : arena.allocateFrom(JAVA_FLOAT, covariance)), r,
                    (normals == null ? MemorySegment.NULL : arena.allocateFrom(JAVA_FLOAT, normals)),
                    (normals == null ? 0L : (long) normals.length), alpha, out, detail), detail);
            return MonteCarloF32.read(out);
        }
    }
    private static final MethodHandle ENCOUNTER_PLANE_RTN = bind("encounter_plane_rtn", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** encounter plane rtn.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @param c1Rtn native c1Rtn input in the units described by this class
     * @param c2Rtn native c2Rtn input in the units described by this class
     * @return the Encounter result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Encounter encounterPlaneRtn(State s1, State s2, Cov3 c1Rtn, Cov3 c2Rtn) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(40, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_PLANE_RTN, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), (c1Rtn == null ? MemorySegment.NULL : c1Rtn.pack(arena)), (c2Rtn == null ? MemorySegment.NULL : c2Rtn.pack(arena)), out, detail), detail);
            return Encounter.read(out);
        }
    }
    private static final MethodHandle ENCOUNTER_PLANE_RTN_F32 = bind("encounter_plane_rtn_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** encounter plane rtn.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @param c1Rtn native c1Rtn input in the units described by this class
     * @param c2Rtn native c2Rtn input in the units described by this class
     * @return the EncounterF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static EncounterF32 encounterPlaneRtn(StateF32 s1, StateF32 s2, Cov3F32 c1Rtn, Cov3F32 c2Rtn) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(20, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(ENCOUNTER_PLANE_RTN_F32, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), (c1Rtn == null ? MemorySegment.NULL : c1Rtn.pack(arena)), (c2Rtn == null ? MemorySegment.NULL : c2Rtn.pack(arena)), out, detail), detail);
            return EncounterF32.read(out);
        }
    }
    private static final MethodHandle RELATIVE_STATE_RTN = bind("relative_state_rtn", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** relative state rtn.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the State result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static State relativeStateRtn(State s1, State s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(RELATIVE_STATE_RTN, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return State.read(out);
        }
    }
    private static final MethodHandle RELATIVE_STATE_RTN_F32 = bind("relative_state_rtn_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** relative state rtn.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the StateF32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static StateF32 relativeStateRtn(StateF32 s1, StateF32 s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(RELATIVE_STATE_RTN_F32, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return StateF32.read(out);
        }
    }
    private static final MethodHandle MISS_VECTOR_RTN = bind("miss_vector_rtn", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** miss vector rtn.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the Vec3 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Vec3 missVectorRtn(State s1, State s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MISS_VECTOR_RTN, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return Vec3.read(out);
        }
    }
    private static final MethodHandle MISS_VECTOR_RTN_F32 = bind("miss_vector_rtn_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** miss vector rtn.
     * @param s1 native s1 input in the units described by this class
     * @param s2 native s2 input in the units described by this class
     * @return the Vec3F32 result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static Vec3F32 missVectorRtn(StateF32 s1, StateF32 s2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(12, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MISS_VECTOR_RTN_F32, (s1 == null ? MemorySegment.NULL : s1.pack(arena)), (s2 == null ? MemorySegment.NULL : s2.pack(arena)), out, detail), detail);
            return Vec3F32.read(out);
        }
    }

    private static final MethodHandle MAHALANOBIS_3D = bind("mahalanobis_3d", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** distance in standard deviations between two states with covariances.
     * @param r1 native r1 input in the units described by this class
     * @param r2 native r2 input in the units described by this class
     * @param c1 native c1 input in the units described by this class
     * @param c2 native c2 input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double mahalanobis3d(Vec3 r1, Vec3 r2, Cov3 c1, Cov3 c2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_3D, (r1 == null ? MemorySegment.NULL : r1.pack(arena)), (r2 == null ? MemorySegment.NULL : r2.pack(arena)), (c1 == null ? MemorySegment.NULL : c1.pack(arena)), (c2 == null ? MemorySegment.NULL : c2.pack(arena)), out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle MAHALANOBIS_3D_F32 = bind("mahalanobis_3d_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** distance in standard deviations between two states with covariances.
     * @param r1 native r1 input in the units described by this class
     * @param r2 native r2 input in the units described by this class
     * @param c1 native c1 input in the units described by this class
     * @param c2 native c2 input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float mahalanobis3d(Vec3F32 r1, Vec3F32 r2, Cov3F32 c1, Cov3F32 c2) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_3D_F32, (r1 == null ? MemorySegment.NULL : r1.pack(arena)), (r2 == null ? MemorySegment.NULL : r2.pack(arena)), (c1 == null ? MemorySegment.NULL : c1.pack(arena)), (c2 == null ? MemorySegment.NULL : c2.pack(arena)), out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle MAHALANOBIS_3D_COMBINED = bind("mahalanobis_3d_combined", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** distance in standard deviations for one miss vector and one combined covariance.
     * @param r native r input in the units described by this class
     * @param c native c input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double mahalanobis3dCombined(Vec3 r, Cov3 c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_3D_COMBINED, (r == null ? MemorySegment.NULL : r.pack(arena)), (c == null ? MemorySegment.NULL : c.pack(arena)), out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle MAHALANOBIS_3D_COMBINED_F32 = bind("mahalanobis_3d_combined_f32", ADDRESS, ADDRESS, ADDRESS, ADDRESS);

    /** distance in standard deviations for one miss vector and one combined covariance.
     * @param r native r input in the units described by this class
     * @param c native c input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float mahalanobis3dCombined(Vec3F32 r, Cov3F32 c) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_3D_COMBINED_F32, (r == null ? MemorySegment.NULL : r.pack(arena)), (c == null ? MemorySegment.NULL : c.pack(arena)), out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }
    private static final MethodHandle MAHALANOBIS_3D_TAIL = bind("mahalanobis_3d_tail", JAVA_DOUBLE, ADDRESS, ADDRESS);

    /** chance that a three-dimensional normal error is at least d standard deviations long.
     * @param d native d input in the units described by this class
     * @return the double result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static double mahalanobis3dTail(double d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_3D_TAIL, d, out, detail), detail);
            return out.get(JAVA_DOUBLE, 0);
        }
    }
    private static final MethodHandle MAHALANOBIS_3D_TAIL_F32 = bind("mahalanobis_3d_tail_f32", JAVA_FLOAT, ADDRESS, ADDRESS);

    /** chance that a three-dimensional normal error is at least d standard deviations long.
     * @param d native d input in the units described by this class
     * @return the float result, copied into Java memory
     * @throws ConjunctionException if the C library rejects the input or cannot compute the result
     */
    public static float mahalanobis3dTail(float d) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(208, 8);
            check((int) invoke(MAHALANOBIS_3D_TAIL_F32, d, out, detail), detail);
            return out.get(JAVA_FLOAT, 0);
        }
    }

    private static final MethodHandle VERSION = NativeLibrary.bind("rm_conjunction_version",
            FunctionDescriptor.of(ADDRESS));
    private static final MethodHandle KIND = bind("error_kind", JAVA_INT);
    private static final MethodHandle KIND_NAME = NativeLibrary.bind("rm_conjunction_error_kind_name",
            FunctionDescriptor.of(ADDRESS, JAVA_INT));

    /** Reads the native version.
     * @return the version text
     */
    // FFM access is required by this native binding; pointer lifetimes follow the C header.
    @SuppressWarnings("restricted")
    public static String version() {
        return ((MemorySegment) invoke(VERSION)).reinterpret(128).getString(0);
    }

    /** Decodes a C status, for interoperability with existing C callers.
     * @param code an encoded C status
     * @return the error kind
     */
    public static ConjunctionException.Kind errorKind(int code) {
        return ConjunctionException.Kind.fromCode((int) invoke(KIND, code));
    }

    /** Reads the C error kind name.
     * @param code an encoded C status
     * @return the static kind name copied to Java
     */
    // FFM access is required by this native binding; pointer lifetimes follow the C header.
    @SuppressWarnings("restricted")
    public static String errorKindName(int code) {
        return ((MemorySegment) invoke(KIND_NAME, code)).reinterpret(128).getString(0);
    }
    // BEGIN GENERATED UNCERTAIN (python3 -I tools/gen_java_uncertain.py)
    private static final MethodHandle PC_FOSTER_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_foster_propagate", Propagation.descriptor());
    private static final String[] PC_FOSTER_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Pc of Foster. Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcFoster(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_FOSTER_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcFosterPropagate(vs[0], vs[1]);
    }

    /** Pc of Foster. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcFosterPropagate(double[] value, double[] stdDev) {
        return pcFosterPropagate(value, stdDev, null);
    }

    /** Pc of Foster. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcFosterPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_FOSTER_PROPAGATE, PC_FOSTER_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle PC_CHAN_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_chan_propagate", Propagation.descriptor());
    private static final String[] PC_CHAN_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Pc of Chan. Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcChan(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_CHAN_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcChanPropagate(vs[0], vs[1]);
    }

    /** Pc of Chan. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcChanPropagate(double[] value, double[] stdDev) {
        return pcChanPropagate(value, stdDev, null);
    }

    /** Pc of Chan. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcChanPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_CHAN_PROPAGATE, PC_CHAN_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle PC_SMALL_RADIUS_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_small_radius_propagate", Propagation.descriptor());
    private static final String[] PC_SMALL_RADIUS_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Small-radius Pc. Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcSmallRadius(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_SMALL_RADIUS_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcSmallRadiusPropagate(vs[0], vs[1]);
    }

    /** Small-radius Pc. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcSmallRadiusPropagate(double[] value, double[] stdDev) {
        return pcSmallRadiusPropagate(value, stdDev, null);
    }

    /** Small-radius Pc. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcSmallRadiusPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_SMALL_RADIUS_PROPAGATE, PC_SMALL_RADIUS_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle PRINCIPAL_2D_PROPAGATE = NativeLibrary.bind("rm_conjunction_principal_2d_propagate", Propagation.descriptor());
    private static final String[] PRINCIPAL_2D_INPUTS = {"sxx", "sxy", "syy"};

    /** Principal form (major variance, minor variance, angle). Uses one measured value per input in plain order.
     * @param sxx the measured input sxx
     * @param sxy the measured input sxy
     * @param syy the measured input syy
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPrincipal2 principal2d(Measured sxx, Measured sxy, Measured syy) {
        double[][] vs = Propagation.split(PRINCIPAL_2D_INPUTS, sxx, sxy, syy);
        return principal2dPropagate(vs[0], vs[1]);
    }

    /** Principal form (major variance, minor variance, angle). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPrincipal2 principal2dPropagate(double[] value, double[] stdDev) {
        return principal2dPropagate(value, stdDev, null);
    }

    /** Principal form (major variance, minor variance, angle). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPrincipal2 principal2dPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PRINCIPAL_2D_PROPAGATE, PRINCIPAL_2D_INPUTS,
            3, value, stdDev, correlation);
        return new UncertainPrincipal2(r[0], r[1], r[2]);
    }

    private static final MethodHandle NORMAL_INTERVAL_PROPAGATE = NativeLibrary.bind("rm_conjunction_normal_interval_propagate", Propagation.descriptor());
    private static final String[] NORMAL_INTERVAL_INPUTS = {"lo", "hi"};

    /** Normal interval probability. Uses one measured value per input in plain order.
     * @param lo the measured input lo
     * @param hi the measured input hi
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalInterval(Measured lo, Measured hi) {
        double[][] vs = Propagation.split(NORMAL_INTERVAL_INPUTS, lo, hi);
        return normalIntervalPropagate(vs[0], vs[1]);
    }

    /** Normal interval probability. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalIntervalPropagate(double[] value, double[] stdDev) {
        return normalIntervalPropagate(value, stdDev, null);
    }

    /** Normal interval probability. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalIntervalPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(NORMAL_INTERVAL_PROPAGATE, NORMAL_INTERVAL_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle NORMAL_CENTRED_PROPAGATE = NativeLibrary.bind("rm_conjunction_normal_centred_propagate", Propagation.descriptor());
    private static final String[] NORMAL_CENTRED_INPUTS = {"centre", "half"};

    /** Normal centred interval probability. Uses one measured value per input in plain order.
     * @param centre the measured input centre
     * @param half the measured input half
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalCentred(Measured centre, Measured half) {
        double[][] vs = Propagation.split(NORMAL_CENTRED_INPUTS, centre, half);
        return normalCentredPropagate(vs[0], vs[1]);
    }

    /** Normal centred interval probability. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalCentredPropagate(double[] value, double[] stdDev) {
        return normalCentredPropagate(value, stdDev, null);
    }

    /** Normal centred interval probability. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalCentredPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(NORMAL_CENTRED_PROPAGATE, NORMAL_CENTRED_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle NORMAL_UPPER_TAIL_PROPAGATE = NativeLibrary.bind("rm_conjunction_normal_upper_tail_propagate", Propagation.descriptor());
    private static final String[] NORMAL_UPPER_TAIL_INPUTS = {"x"};

    /** Normal upper tail, input x. Uses one measured value per input in plain order.
     * @param x the measured input x
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalUpperTail(Measured x) {
        double[][] vs = Propagation.split(NORMAL_UPPER_TAIL_INPUTS, x);
        return normalUpperTailPropagate(vs[0], vs[1]);
    }

    /** Normal upper tail, input x. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalUpperTailPropagate(double[] value, double[] stdDev) {
        return normalUpperTailPropagate(value, stdDev, null);
    }

    /** Normal upper tail, input x. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalUpperTailPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(NORMAL_UPPER_TAIL_PROPAGATE, NORMAL_UPPER_TAIL_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle NORMAL_UPPER_QUANTILE_PROPAGATE = NativeLibrary.bind("rm_conjunction_normal_upper_quantile_propagate", Propagation.descriptor());
    private static final String[] NORMAL_UPPER_QUANTILE_INPUTS = {"q"};

    /** Normal upper quantile, input q. Uses one measured value per input in plain order.
     * @param q the measured input q
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalUpperQuantile(Measured q) {
        double[][] vs = Propagation.split(NORMAL_UPPER_QUANTILE_INPUTS, q);
        return normalUpperQuantilePropagate(vs[0], vs[1]);
    }

    /** Normal upper quantile, input q. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalUpperQuantilePropagate(double[] value, double[] stdDev) {
        return normalUpperQuantilePropagate(value, stdDev, null);
    }

    /** Normal upper quantile, input q. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalUpperQuantilePropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(NORMAL_UPPER_QUANTILE_PROPAGATE, NORMAL_UPPER_QUANTILE_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle NORMAL_QUANTILE_PROPAGATE = NativeLibrary.bind("rm_conjunction_normal_quantile_propagate", Propagation.descriptor());
    private static final String[] NORMAL_QUANTILE_INPUTS = {"p"};

    /** Normal quantile, input p. Uses one measured value per input in plain order.
     * @param p the measured input p
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalQuantile(Measured p) {
        double[][] vs = Propagation.split(NORMAL_QUANTILE_INPUTS, p);
        return normalQuantilePropagate(vs[0], vs[1]);
    }

    /** Normal quantile, input p. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalQuantilePropagate(double[] value, double[] stdDev) {
        return normalQuantilePropagate(value, stdDev, null);
    }

    /** Normal quantile, input p. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult normalQuantilePropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(NORMAL_QUANTILE_PROPAGATE, NORMAL_QUANTILE_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle APSIS_GAP_PROPAGATE = NativeLibrary.bind("rm_conjunction_apsis_gap_propagate", Propagation.descriptor());
    private static final String[] APSIS_GAP_INPUTS = {"a1", "e1", "a2", "e2"};

    /** Apsis gap. Uses one measured value per input in plain order.
     * @param a1 the measured input a1
     * @param e1 the measured input e1
     * @param a2 the measured input a2
     * @param e2 the measured input e2
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult apsisGap(Measured a1, Measured e1, Measured a2, Measured e2) {
        double[][] vs = Propagation.split(APSIS_GAP_INPUTS, a1, e1, a2, e2);
        return apsisGapPropagate(vs[0], vs[1]);
    }

    /** Apsis gap. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult apsisGapPropagate(double[] value, double[] stdDev) {
        return apsisGapPropagate(value, stdDev, null);
    }

    /** Apsis gap. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult apsisGapPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(APSIS_GAP_PROPAGATE, APSIS_GAP_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle ENCOUNTER_DURATION_PROPAGATE = NativeLibrary.bind("rm_conjunction_encounter_duration_propagate", Propagation.descriptor());
    private static final String[] ENCOUNTER_DURATION_INPUTS = {"miss", "speed", "d"};

    /** Encounter duration. Uses one measured value per input in plain order.
     * @param miss the measured input miss
     * @param speed the measured input speed
     * @param d the measured input d
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult encounterDuration(Measured miss, Measured speed, Measured d) {
        double[][] vs = Propagation.split(ENCOUNTER_DURATION_INPUTS, miss, speed, d);
        return encounterDurationPropagate(vs[0], vs[1]);
    }

    /** Encounter duration. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult encounterDurationPropagate(double[] value, double[] stdDev) {
        return encounterDurationPropagate(value, stdDev, null);
    }

    /** Encounter duration. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult encounterDurationPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(ENCOUNTER_DURATION_PROPAGATE, ENCOUNTER_DURATION_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle PC_MAX_SMALL_RADIUS_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_max_small_radius_propagate", Propagation.descriptor());
    private static final String[] PC_MAX_SMALL_RADIUS_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Maximum Pc and scale (pc, k). Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxSmallRadius(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_MAX_SMALL_RADIUS_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcMaxSmallRadiusPropagate(vs[0], vs[1]);
    }

    /** Maximum Pc and scale (pc, k). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxSmallRadiusPropagate(double[] value, double[] stdDev) {
        return pcMaxSmallRadiusPropagate(value, stdDev, null);
    }

    /** Maximum Pc and scale (pc, k). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxSmallRadiusPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_MAX_SMALL_RADIUS_PROPAGATE, PC_MAX_SMALL_RADIUS_INPUTS,
            2, value, stdDev, correlation);
        return new UncertainPcMax(r[0], r[1]);
    }

    private static final MethodHandle PC_MAX_MAJOR_AXIS_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_max_major_axis_propagate", Propagation.descriptor());
    private static final String[] PC_MAX_MAJOR_AXIS_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Maximum Pc and scale with the major axis (pc, k). Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxMajorAxis(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_MAX_MAJOR_AXIS_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcMaxMajorAxisPropagate(vs[0], vs[1]);
    }

    /** Maximum Pc and scale with the major axis (pc, k). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxMajorAxisPropagate(double[] value, double[] stdDev) {
        return pcMaxMajorAxisPropagate(value, stdDev, null);
    }

    /** Maximum Pc and scale with the major axis (pc, k). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxMajorAxisPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_MAX_MAJOR_AXIS_PROPAGATE, PC_MAX_MAJOR_AXIS_INPUTS,
            2, value, stdDev, correlation);
        return new UncertainPcMax(r[0], r[1]);
    }

    private static final MethodHandle PC_MAX_ORIENTATION_SCALE_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_max_orientation_scale_propagate", Propagation.descriptor());
    private static final String[] PC_MAX_ORIENTATION_SCALE_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Maximum Pc and scale over orientation (pc, k). Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxOrientationScale(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_MAX_ORIENTATION_SCALE_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcMaxOrientationScalePropagate(vs[0], vs[1]);
    }

    /** Maximum Pc and scale over orientation (pc, k). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxOrientationScalePropagate(double[] value, double[] stdDev) {
        return pcMaxOrientationScalePropagate(value, stdDev, null);
    }

    /** Maximum Pc and scale over orientation (pc, k). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPcMax pcMaxOrientationScalePropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_MAX_ORIENTATION_SCALE_PROPAGATE, PC_MAX_ORIENTATION_SCALE_INPUTS,
            2, value, stdDev, correlation);
        return new UncertainPcMax(r[0], r[1]);
    }

    private static final MethodHandle PC_ORIENTATION_BOUNDS_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_orientation_bounds_propagate", Propagation.descriptor());
    private static final String[] PC_ORIENTATION_BOUNDS_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Pc bounds over orientation (lo, hi). Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPair pcOrientationBounds(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_ORIENTATION_BOUNDS_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcOrientationBoundsPropagate(vs[0], vs[1]);
    }

    /** Pc bounds over orientation (lo, hi). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPair pcOrientationBoundsPropagate(double[] value, double[] stdDev) {
        return pcOrientationBoundsPropagate(value, stdDev, null);
    }

    /** Pc bounds over orientation (lo, hi). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPair pcOrientationBoundsPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_ORIENTATION_BOUNDS_PROPAGATE, PC_ORIENTATION_BOUNDS_INPUTS,
            2, value, stdDev, correlation);
        return new UncertainPair(r[0], r[1]);
    }

    private static final MethodHandle PC_EQUAL_AREA_SQUARE_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_equal_area_square_propagate", Propagation.descriptor());
    private static final String[] PC_EQUAL_AREA_SQUARE_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r"};

    /** Equal-area-square Pc. Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcEqualAreaSquare(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r) {
        double[][] vs = Propagation.split(PC_EQUAL_AREA_SQUARE_INPUTS, xm, zm, sxx, sxz, szz, r);
        return pcEqualAreaSquarePropagate(vs[0], vs[1]);
    }

    /** Equal-area-square Pc. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcEqualAreaSquarePropagate(double[] value, double[] stdDev) {
        return pcEqualAreaSquarePropagate(value, stdDev, null);
    }

    /** Equal-area-square Pc. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcEqualAreaSquarePropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_EQUAL_AREA_SQUARE_PROPAGATE, PC_EQUAL_AREA_SQUARE_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle PC_SMALL_RADIUS_SCALED_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_small_radius_scaled_propagate", Propagation.descriptor());
    private static final String[] PC_SMALL_RADIUS_SCALED_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r", "k"};

    /** Scaled small-radius Pc. Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @param k the measured input k
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcSmallRadiusScaled(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r, Measured k) {
        double[][] vs = Propagation.split(PC_SMALL_RADIUS_SCALED_INPUTS, xm, zm, sxx, sxz, szz, r, k);
        return pcSmallRadiusScaledPropagate(vs[0], vs[1]);
    }

    /** Scaled small-radius Pc. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcSmallRadiusScaledPropagate(double[] value, double[] stdDev) {
        return pcSmallRadiusScaledPropagate(value, stdDev, null);
    }

    /** Scaled small-radius Pc. Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainResult pcSmallRadiusScaledPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_SMALL_RADIUS_SCALED_PROPAGATE, PC_SMALL_RADIUS_SCALED_INPUTS,
            1, value, stdDev, correlation);
        return r[0];
    }

    private static final MethodHandle PC_DILUTION_SCALES_PROPAGATE = NativeLibrary.bind("rm_conjunction_pc_dilution_scales_propagate", Propagation.descriptor());
    private static final String[] PC_DILUTION_SCALES_INPUTS = {"xm", "zm", "sxx", "sxz", "szz", "r", "threshold"};

    /** Dilution scales (lo, hi). Uses one measured value per input in plain order.
     * @param xm the measured input xm
     * @param zm the measured input zm
     * @param sxx the measured input sxx
     * @param sxz the measured input sxz
     * @param szz the measured input szz
     * @param r the measured input r
     * @param threshold the measured input threshold
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPair pcDilutionScales(Measured xm, Measured zm, Measured sxx, Measured sxz, Measured szz, Measured r, Measured threshold) {
        double[][] vs = Propagation.split(PC_DILUTION_SCALES_INPUTS, xm, zm, sxx, sxz, szz, r, threshold);
        return pcDilutionScalesPropagate(vs[0], vs[1]);
    }

    /** Dilution scales (lo, hi). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @return the result with its uncertainty, independent inputs
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPair pcDilutionScalesPropagate(double[] value, double[] stdDev) {
        return pcDilutionScalesPropagate(value, stdDev, null);
    }

    /** Dilution scales (lo, hi). Takes arrays and a correlation matrix.
     * @param value the nominal values, in the order of the plain function
     * @param stdDev the standard deviations, in the same units, zero for an exact input
     * @param correlation a symmetric square matrix with unit diagonal, or null
     * @return the result with its uncertainty
     * @throws ConjunctionException if the input is rejected or no output remains
     */
    public static UncertainPair pcDilutionScalesPropagate(double[] value, double[] stdDev, double[][] correlation) {
        UncertainResult[] r = Propagation.run(PC_DILUTION_SCALES_PROPAGATE, PC_DILUTION_SCALES_INPUTS,
            2, value, stdDev, correlation);
        return new UncertainPair(r[0], r[1]);
    }
    // END GENERATED UNCERTAIN
}
