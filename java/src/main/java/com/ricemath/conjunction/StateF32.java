package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native state_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param rX the rX component
 * @param rY the rY component
 * @param rZ the rZ component
 * @param vX the vX component
 * @param vY the vY component
 * @param vZ the vZ component
 */
public record StateF32(float rX, float rY, float rZ, float vX, float vY, float vZ) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(24, 4);
        value.set(JAVA_FLOAT, 0, rX);
        value.set(JAVA_FLOAT, 4, rY);
        value.set(JAVA_FLOAT, 8, rZ);
        value.set(JAVA_FLOAT, 12, vX);
        value.set(JAVA_FLOAT, 16, vY);
        value.set(JAVA_FLOAT, 20, vZ);
        return value;
    }
    static StateF32 read(MemorySegment value) {
        return new StateF32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8), value.get(JAVA_FLOAT, 12), value.get(JAVA_FLOAT, 16), value.get(JAVA_FLOAT, 20));
    }
}
