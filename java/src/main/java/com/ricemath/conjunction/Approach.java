package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native approach value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param t the t component
 * @param miss the miss component
 * @param speed the speed component
 */
public record Approach(double t, double miss, double speed) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(24, 8);
        value.set(JAVA_DOUBLE, 0, t);
        value.set(JAVA_DOUBLE, 8, miss);
        value.set(JAVA_DOUBLE, 16, speed);
        return value;
    }
    static Approach read(MemorySegment value) {
        return new Approach(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16));
    }
}
