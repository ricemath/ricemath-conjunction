package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native principal2 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param varMajor the varMajor component
 * @param varMinor the varMinor component
 * @param angle the angle component
 */
public record Principal2(double varMajor, double varMinor, double angle) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(24, 8);
        value.set(JAVA_DOUBLE, 0, varMajor);
        value.set(JAVA_DOUBLE, 8, varMinor);
        value.set(JAVA_DOUBLE, 16, angle);
        return value;
    }
    static Principal2 read(MemorySegment value) {
        return new Principal2(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16));
    }
}
