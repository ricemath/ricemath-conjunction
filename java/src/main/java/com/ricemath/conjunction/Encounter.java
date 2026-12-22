package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native encounter value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param xm the xm component
 * @param zm the zm component
 * @param sxx the sxx component
 * @param sxz the sxz component
 * @param szz the szz component
 */
public record Encounter(double xm, double zm, double sxx, double sxz, double szz) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(40, 8);
        value.set(JAVA_DOUBLE, 0, xm);
        value.set(JAVA_DOUBLE, 8, zm);
        value.set(JAVA_DOUBLE, 16, sxx);
        value.set(JAVA_DOUBLE, 24, sxz);
        value.set(JAVA_DOUBLE, 32, szz);
        return value;
    }
    static Encounter read(MemorySegment value) {
        return new Encounter(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16), value.get(JAVA_DOUBLE, 24), value.get(JAVA_DOUBLE, 32));
    }
}
