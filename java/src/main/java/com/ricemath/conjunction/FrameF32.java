package com.ricemath.conjunction;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;

/** Native frame_f32 value. Lengths use L, times t, variances L squared; axes are unitless.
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
public record FrameF32(float xX, float xY, float xZ, float yX, float yY, float yZ, float zX, float zY, float zZ) {
    MemorySegment pack(Arena arena) {
        MemorySegment value = arena.allocate(36, 4);
        value.set(JAVA_FLOAT, 0, xX);
        value.set(JAVA_FLOAT, 4, xY);
        value.set(JAVA_FLOAT, 8, xZ);
        value.set(JAVA_FLOAT, 12, yX);
        value.set(JAVA_FLOAT, 16, yY);
        value.set(JAVA_FLOAT, 20, yZ);
        value.set(JAVA_FLOAT, 24, zX);
        value.set(JAVA_FLOAT, 28, zY);
        value.set(JAVA_FLOAT, 32, zZ);
        return value;
    }
    static FrameF32 read(MemorySegment value) {
        return new FrameF32(value.get(JAVA_FLOAT, 0), value.get(JAVA_FLOAT, 4), value.get(JAVA_FLOAT, 8), value.get(JAVA_FLOAT, 12), value.get(JAVA_FLOAT, 16), value.get(JAVA_FLOAT, 20), value.get(JAVA_FLOAT, 24), value.get(JAVA_FLOAT, 28), value.get(JAVA_FLOAT, 32));
    }
}
