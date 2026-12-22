package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native principal2_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param varMajor the varMajor component
 * @param varMinor the varMinor component
 * @param angle the angle component
 */
public record Principal2F32(float varMajor, float varMinor, float angle) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(12, 4);
        value.set(JAVA_FLOAT, 0, varMajor);
        value.set(JAVA_FLOAT, 4, varMinor);
        value.set(JAVA_FLOAT, 8, angle);
        return value;
    }
    static Principal2F32 read(MemorySegment value) {
        return new Principal2F32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8));
    }
}
