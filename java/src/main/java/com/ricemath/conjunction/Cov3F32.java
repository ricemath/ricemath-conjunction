package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native cov3_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param xx the xx component
 * @param xy the xy component
 * @param xz the xz component
 * @param yy the yy component
 * @param yz the yz component
 * @param zz the zz component
 */
public record Cov3F32(float xx, float xy, float xz, float yy, float yz, float zz) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(24, 4);
        value.set(JAVA_FLOAT, 0, xx);
        value.set(JAVA_FLOAT, 4, xy);
        value.set(JAVA_FLOAT, 8, xz);
        value.set(JAVA_FLOAT, 12, yy);
        value.set(JAVA_FLOAT, 16, yz);
        value.set(JAVA_FLOAT, 20, zz);
        return value;
    }
    static Cov3F32 read(MemorySegment value) {
        return new Cov3F32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8), value.get(JAVA_FLOAT, 12), value.get(JAVA_FLOAT, 16), value.get(JAVA_FLOAT, 20));
    }
}
