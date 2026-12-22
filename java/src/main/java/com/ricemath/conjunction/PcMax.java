package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native pc_max value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param pc the pc component
 * @param k the k component
 */
public record PcMax(double pc, double k) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(16, 8);
        value.set(JAVA_DOUBLE, 0, pc);
        value.set(JAVA_DOUBLE, 8, k);
        return value;
    }
    static PcMax read(MemorySegment value) {
        return new PcMax(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8));
    }
}
