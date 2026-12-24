package com.ricemath.conjunction;

import java.lang.foreign.MemorySegment;
import static java.lang.foreign.ValueLayout.*;

/** A native failure with all fields of the caller owned C error detail.
 * Numeric fields are valid only when the corresponding bit in {@link #set()} is present.
 * Unsigned 64 bit fields preserve their raw bits in Java longs.
 */
public final class ConjunctionException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error categories. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** No finite value. */ NO_VALUE,
        /** Iteration did not converge. */ NO_CONVERGENCE,
        /** Null native pointer. */ NULL_POINTER,
        /** Caught native panic. */ PANIC,
        /** Unknown error. */ UNKNOWN_ERROR,
        /** Output has no single linear uncertainty. */ UNAVAILABLE;

        static Kind fromCode(int code) {
            int low = code & 255;
            return low < values().length ? values()[low] : UNKNOWN_ERROR;
        }
    }

    /** Stored kind detail. */
    private final Kind kind;
    /** Stored code detail. */
    private final int code;
    /** Stored set detail. */
    private final int set;
    /** Stored expected detail. */
    private final long expected;
    /** Stored found detail. */
    private final long found;
    /** Stored index detail. */
    private final long index;
    /** Stored expectedValue detail. */
    private final double expectedValue;
    /** Stored foundValue detail. */
    private final double foundValue;
    /** Stored field detail. */
    private final String field;
    /** Stored reason detail. */
    private final String reason;

    ConjunctionException(MemorySegment detail) {
        super(Kind.fromCode(detail.get(JAVA_INT, 0)) + ": " + detail.getString(48)
                + ": " + detail.getString(80));
        code = detail.get(JAVA_INT, 0);
        kind = Kind.fromCode(code);
        set = detail.get(JAVA_INT, 4);
        expected = detail.get(JAVA_LONG, 8);
        found = detail.get(JAVA_LONG, 16);
        index = detail.get(JAVA_LONG, 24);
        expectedValue = detail.get(JAVA_DOUBLE, 32);
        foundValue = detail.get(JAVA_DOUBLE, 40);
        field = detail.getString(48);
        reason = detail.getString(80);
    }

    ConjunctionException(Kind kind, String field, String reason, int position) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        this.code = kind.ordinal() | ((position + 1) << 8);
        this.set = 0;
        this.expected = 0;
        this.found = 0;
        this.index = 0;
        this.expectedValue = 0;
        this.foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    /** Returns the native category.
     * @return the category */
    public Kind kind() { return kind; }
    /** Returns the encoded C status.
     * @return the diagnostic code */
    public int code() { return code; }
    /** Returns the validity mask: expected=1, found=2, index=4, expectedValue=8, foundValue=16.
     *
     * @return the mask
     */
    public int set() { return set; }
    /** Returns the expected unsigned count.
     * @return raw count bits */
    public long expected() { return expected; }
    /** Returns the found unsigned count.
     * @return raw count bits */
    public long found() { return found; }
    /** Returns the unsigned index.
     * @return raw index bits */
    public long index() { return index; }
    /** Returns the expected numeric value.
     * @return expected value */
    public double expectedValue() { return expectedValue; }
    /** Returns the found numeric value.
     * @return found value */
    public double foundValue() { return foundValue; }
    /** Returns the core input name.
     * @return the input name */
    public String field() { return field; }
    /** Returns the core reason.
     * @return the reason */
    public String reason() { return reason; }
    /** Returns the zero based C argument position, or -1 when absent.
     * @return the position */
    public int argumentPosition() { return (code >>> 8) - 1; }
}
