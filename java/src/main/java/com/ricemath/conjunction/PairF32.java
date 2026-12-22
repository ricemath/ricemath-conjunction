package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native pair_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param lo the lo component
 * @param hi the hi component
 */
public record PairF32(float lo, float hi) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(8, 4);
        value.set(JAVA_FLOAT, 0, lo);
        value.set(JAVA_FLOAT, 4, hi);
        return value;
    }
    static PairF32 read(MemorySegment value) {
        return new PairF32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4));
    }
}
