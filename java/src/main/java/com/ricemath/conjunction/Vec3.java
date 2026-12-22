package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native vec3 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param x the x component
 * @param y the y component
 * @param z the z component
 */
public record Vec3(double x, double y, double z) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(24, 8);
        value.set(JAVA_DOUBLE, 0, x);
        value.set(JAVA_DOUBLE, 8, y);
        value.set(JAVA_DOUBLE, 16, z);
        return value;
    }
    static Vec3 read(MemorySegment value) {
        return new Vec3(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16));
    }
}
