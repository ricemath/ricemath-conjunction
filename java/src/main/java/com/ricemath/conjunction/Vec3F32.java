package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native vec3_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param x the x component
 * @param y the y component
 * @param z the z component
 */
public record Vec3F32(float x, float y, float z) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(12, 4);
        value.set(JAVA_FLOAT, 0, x);
        value.set(JAVA_FLOAT, 4, y);
        value.set(JAVA_FLOAT, 8, z);
        return value;
    }
    static Vec3F32 read(MemorySegment value) {
        return new Vec3F32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8));
    }
}
