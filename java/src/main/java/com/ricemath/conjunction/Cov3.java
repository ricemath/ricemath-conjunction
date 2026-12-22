package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native cov3 value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param xx the xx component
 * @param xy the xy component
 * @param xz the xz component
 * @param yy the yy component
 * @param yz the yz component
 * @param zz the zz component
 */
public record Cov3(double xx, double xy, double xz, double yy, double yz, double zz) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(48, 8);
        value.set(JAVA_DOUBLE, 0, xx);
        value.set(JAVA_DOUBLE, 8, xy);
        value.set(JAVA_DOUBLE, 16, xz);
        value.set(JAVA_DOUBLE, 24, yy);
        value.set(JAVA_DOUBLE, 32, yz);
        value.set(JAVA_DOUBLE, 40, zz);
        return value;
    }
    static Cov3 read(MemorySegment value) {
        return new Cov3(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16), value.get(JAVA_DOUBLE, 24), value.get(JAVA_DOUBLE, 32), value.get(JAVA_DOUBLE, 40));
    }
}
