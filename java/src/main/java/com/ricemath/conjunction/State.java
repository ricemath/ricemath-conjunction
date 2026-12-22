package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native state value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param rX the rX component
 * @param rY the rY component
 * @param rZ the rZ component
 * @param vX the vX component
 * @param vY the vY component
 * @param vZ the vZ component
 */
public record State(double rX, double rY, double rZ, double vX, double vY, double vZ) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(48, 8);
        value.set(JAVA_DOUBLE, 0, rX);
        value.set(JAVA_DOUBLE, 8, rY);
        value.set(JAVA_DOUBLE, 16, rZ);
        value.set(JAVA_DOUBLE, 24, vX);
        value.set(JAVA_DOUBLE, 32, vY);
        value.set(JAVA_DOUBLE, 40, vZ);
        return value;
    }
    static State read(MemorySegment value) {
        return new State(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16), value.get(JAVA_DOUBLE, 24), value.get(JAVA_DOUBLE, 32), value.get(JAVA_DOUBLE, 40));
    }
}
