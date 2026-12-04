/* C function, Excel ID, scalar arity, help, argument names. Intentionally repeatable. */
UDF(airmass_plane_parallel, AIRMASS_PLANE_PARALLEL, 1, "Airmass of a plane-parallel atmosphere. Zenith in radians; result dimensionless.", "zenith")
UDF(airmass_spherical, AIRMASS_SPHERICAL, 2, "Airmass of a homogeneous spherical atmosphere. Zenith in radians; radius/height and result dimensionless.", "zenith,radius_ratio")
UDF(airmass_exponential, AIRMASS_EXPONENTIAL, 2, "Airmass of an exponential spherical atmosphere. Zenith in radians; radius/scale height and result dimensionless.", "zenith,radius_ratio")
UDF(observed_magnitude, OBSERVED_MAGNITUDE, 3, "Observed magnitude after atmospheric extinction. Magnitude in mag; coefficient in mag/airmass; airmass dimensionless.", "magnitude,coefficient,airmass")
