package com.ricemath.conjunction;

/** A lower and an upper bound, each with its uncertainty.
 * @param lo the lower bound
 * @param hi the upper bound
 */
public record UncertainPair(UncertainResult lo, UncertainResult hi) {}
