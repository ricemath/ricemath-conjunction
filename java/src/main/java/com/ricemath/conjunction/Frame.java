package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;

/** Native frame value. Lengths use L, times t, variances L squared; axes are unitless.
 * @param xX the xX component
 * @param xY the xY component
 * @param xZ the xZ component
 * @param yX the yX component
 * @param yY the yY component
 * @param yZ the yZ component
 * @param zX the zX component
 * @param zY the zY component
 * @param zZ the zZ component
 */
public record Frame(double xX, double xY, double xZ, double yX, double yY, double yZ, double zX, double zY, double zZ) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(72, 8);
        value.set(JAVA_DOUBLE, 0, xX);
        value.set(JAVA_DOUBLE, 8, xY);
        value.set(JAVA_DOUBLE, 16, xZ);
        value.set(JAVA_DOUBLE, 24, yX);
        value.set(JAVA_DOUBLE, 32, yY);
        value.set(JAVA_DOUBLE, 40, yZ);
        value.set(JAVA_DOUBLE, 48, zX);
        value.set(JAVA_DOUBLE, 56, zY);
        value.set(JAVA_DOUBLE, 64, zZ);
        return value;
    }
    static Frame read(MemorySegment value) {
        return new Frame(value.get(JAVA_DOUBLE, 0), value.get(JAVA_DOUBLE, 8), value.get(JAVA_DOUBLE, 16), value.get(JAVA_DOUBLE, 24), value.get(JAVA_DOUBLE, 32), value.get(JAVA_DOUBLE, 40), value.get(JAVA_DOUBLE, 48), value.get(JAVA_DOUBLE, 56), value.get(JAVA_DOUBLE, 64));
    }
}
