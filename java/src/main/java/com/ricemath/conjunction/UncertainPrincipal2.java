package com.ricemath.conjunction;

/** Principal form of a 2D covariance, each field with its uncertainty.
 * @param varMajor the major variance
 * @param varMinor the minor variance
 * @param angle the angle in radians
 */
public record UncertainPrincipal2(UncertainResult varMajor, UncertainResult varMinor,
        UncertainResult angle) {}
