package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native pair value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param lo the lo component
 * @param hi the hi component
 */
public record Pair(double lo, double hi) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(16, 8);
        value.set(JAVA_DOUBLE, 0, lo);
        value.set(JAVA_DOUBLE, 8, hi);
        return value;
    }
    static Pair read(MemorySegment value) {
        return new Pair(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8));
    }
}
