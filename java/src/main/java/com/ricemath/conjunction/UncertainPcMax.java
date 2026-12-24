package com.ricemath.conjunction;

/** Maximum Pc and scale, each with its uncertainty.
 * @param pc the maximum Pc
 * @param k the scale
 */
public record UncertainPcMax(UncertainResult pc, UncertainResult k) {}
