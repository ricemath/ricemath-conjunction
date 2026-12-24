package com.ricemath.conjunction;

/** A measured input: a value and its standard deviation, in the units of the input.
 * @param value the value
 * @param stdDev the finite nonnegative standard deviation
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new ConjunctionException(ConjunctionException.Kind.INVALID_INPUT, "std_dev",
                "standard deviation must be finite and not negative", 1);
        }
    }

    /** Returns an input with no uncertainty.
     * @param x the value
     * @return the exact input */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
