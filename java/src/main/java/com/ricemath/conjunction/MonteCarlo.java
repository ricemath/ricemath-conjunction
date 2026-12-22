package com.ricemath.conjunction;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.JAVA_DOUBLE;
import static java.lang.foreign.ValueLayout.JAVA_LONG;

/** Monte Carlo collision count and probability bounds. Probabilities are unitless.
 * @param hits the number of strict collisions
 * @param samples the number of six-component draws
 * @param pc the hit count divided by the sample count
 * @param lo the lower confidence bound
 * @param hi the upper confidence bound
 */
public record MonteCarlo(long hits, long samples, double pc, double lo, double hi) {
    static MonteCarlo read(MemorySegment value) {
        return new MonteCarlo(value.get(JAVA_LONG, 0), value.get(JAVA_LONG, 8),
                value.get(JAVA_DOUBLE, 16), value.get(JAVA_DOUBLE, 24), value.get(JAVA_DOUBLE, 32));
    }
}
