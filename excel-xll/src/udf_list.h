/* C function, Excel id, calling shape, argument names, help and units. */
UDF(principal_2d, PRINCIPAL_2D, PRINCIPAL, "sxx,sxy,syy", "Return covariance eigenvalues (L^2) and major-axis angle (radians).")
UDF(mahalanobis_2d, MAHALANOBIS_2D, DISTANCE, "e", "Return Mahalanobis miss distance in standard deviations; e: xm,zm (L),sxx,sxz,szz (L^2).")
UDF(pc_small_radius, PC_SMALL_RADIUS, SMALL, "e,r", "Approximate collision probability (dimensionless); e: xm,zm (L),sxx,sxz,szz (L^2); r: radius (L).")
UDF(pc_max_small_radius, PC_MAX_SMALL_RADIUS, MAXIMUM, "e,r", "Maximize small-radius probability over covariance scales k^2 C; return pc,k (dimensionless); e: L,L,L^2,L^2,L^2; r: L.")
