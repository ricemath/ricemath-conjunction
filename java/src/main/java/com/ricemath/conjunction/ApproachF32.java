package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native approach_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param t the t component
 * @param miss the miss component
 * @param speed the speed component
 */
public record ApproachF32(float t, float miss, float speed) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(12, 4);
        value.set(JAVA_FLOAT, 0, t);
        value.set(JAVA_FLOAT, 4, miss);
        value.set(JAVA_FLOAT, 8, speed);
        return value;
    }
    static ApproachF32 read(MemorySegment value) {
        return new ApproachF32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8));
    }
}
