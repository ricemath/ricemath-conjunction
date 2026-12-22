package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native pc_max_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param pc the pc component
 * @param k the k component
 */
public record PcMaxF32(float pc, float k) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(8, 4);
        value.set(JAVA_FLOAT, 0, pc);
        value.set(JAVA_FLOAT, 4, k);
        return value;
    }
    static PcMaxF32 read(MemorySegment value) {
        return new PcMaxF32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4));
    }
}
