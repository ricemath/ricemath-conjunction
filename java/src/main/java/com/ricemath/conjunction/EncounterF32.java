package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native encounter_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param xm the xm component
 * @param zm the zm component
 * @param sxx the sxx component
 * @param sxz the sxz component
 * @param szz the szz component
 */
public record EncounterF32(float xm, float zm, float sxx, float sxz, float szz) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(20, 4);
        value.set(JAVA_FLOAT, 0, xm);
        value.set(JAVA_FLOAT, 4, zm);
        value.set(JAVA_FLOAT, 8, sxx);
        value.set(JAVA_FLOAT, 12, sxz);
        value.set(JAVA_FLOAT, 16, szz);
        return value;
    }
    static EncounterF32 read(MemorySegment value) {
        return new EncounterF32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8), value.get(JAVA_FLOAT, 12), value.get(JAVA_FLOAT, 16));
    }
}
