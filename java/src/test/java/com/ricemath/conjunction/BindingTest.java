package com.ricemath.conjunction;

/** Plain Java binding acceptance tests. */
public final class BindingTest {
    private BindingTest() {}

    /** Runs the acceptance tests.
     * @param args unused
     */
    public static void main(String[] args) {
        if (Conjunction.version().isBlank()) {
            throw new AssertionError("empty native version");
        }
    }
}
