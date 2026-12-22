package com.ricemath.conjunction;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_FLOAT;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

/** Single precision Monte Carlo collision count and probability bounds. Probabilities are unitless.
 * @param hits the number of strict collisions
 * @param samples the number of six-component draws
 * @param pc the hit count divided by the sample count
 * @param lo the lower confidence bound
 * @param hi the upper confidence bound
 */
public record MonteCarloF32(long hits, long samples, float pc, float lo, float hi) {
    static MonteCarloF32 read(MemorySegment value) {
        return new MonteCarloF32(value.get(JAVA_LONG, 0), value.get(JAVA_LONG, 8),
                value.get(JAVA_FLOAT, 16), value.get(JAVA_FLOAT, 20), value.get(JAVA_FLOAT, 24));
    }
}
