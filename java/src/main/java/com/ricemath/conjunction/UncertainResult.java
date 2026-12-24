package com.ricemath.conjunction;

import java.util.Arrays;
import java.util.List;

/** An output with its uncertainty, gradient and warnings. An unavailable output has a reason, and
 * reads of its value, standard deviation and gradient throw the binding exception.
 */
public final class UncertainResult {
    /** A warning about one input. Kind is a native note name such as near_limit.
     * @param kind the note kind
     * @param input the affected input name
     */
    public record Warning(String kind, String input) {
        @Override public String toString() { return kind + " (" + input + ")"; }
    }

    /** Stored value. */
    private final double value;
    /** Stored standard deviation. */
    private final double stdDev;
    /** Stored gradient. */
    private final double[] gradient;
    /** Stored warnings. */
    private final List<Warning> warnings;
    /** Stored reason, or null when available. */
    private final String unavailableReason;

    /** Makes an available result.
     * @param value the value
     * @param stdDev the standard deviation
     * @param gradient the gradient, one entry per input
     * @param warnings the warnings
     */
    public UncertainResult(double value, double stdDev, double[] gradient, List<Warning> warnings) {
        this(value, stdDev, gradient.clone(), List.copyOf(warnings), null);
    }

    private UncertainResult(double value, double stdDev, double[] gradient, List<Warning> warnings,
            String reason) {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        this.warnings = warnings;
        this.unavailableReason = reason;
    }

    /** Makes an unavailable result.
     * @param reason why no single linear uncertainty exists
     * @return the result */
    public static UncertainResult unavailable(String reason) {
        return new UncertainResult(Double.NaN, Double.NaN, new double[0], List.of(), reason);
    }

    private void check() {
        if (unavailableReason != null) {
            throw new ConjunctionException(ConjunctionException.Kind.UNAVAILABLE, "output",
                unavailableReason, -1);
        }
    }

    /** Tells whether the output is available.
     * @return true when available */
    public boolean isAvailable() { return unavailableReason == null; }
    /** Returns the value.
     * @return the value */
    public double value() { check(); return value; }
    /** Returns the standard deviation.
     * @return the standard deviation */
    public double stdDev() { check(); return stdDev; }
    /** Returns a copy of the gradient.
     * @return the gradient */
    public double[] gradient() { check(); return gradient.clone(); }
    /** Returns the warnings.
     * @return the warnings */
    public List<Warning> warnings() { return warnings; }

    @Override public String toString() {
        if (unavailableReason != null) {
            return "UncertainResult[unavailable: " + unavailableReason + "]";
        }
        return "UncertainResult[value=" + value + ", stdDev=" + stdDev + ", gradient="
            + Arrays.toString(gradient) + ", warnings=" + warnings + "]";
    }
}
