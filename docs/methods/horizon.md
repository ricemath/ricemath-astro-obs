# Methods of src/horizon.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## zenith_distance

- What it calculates: the angle z between the zenith and the object, from the hour angle H, the declination d and the latitude p.
- Equation: `hav z = hav(p - d) + cos p cos d hav H`, `z = 2 asin(sqrt(hav z))`, hav x = sin^2(x/2).
- Steps in the code: checks the three angles; computes hav z with the haversine helper, clamps it to at most 1, returns 2 asin(sqrt(hav z)).
- Range and errors: hour angle, declination and latitude are checked by `check_sky` (finite, declination and latitude in their ranges); `InvalidInput` otherwise; `NoValue` when the result is not finite or has no direction.
- **Derivation**: In the spherical triangle of the pole, the zenith and the object, the side from the pole to the zenith is 90 deg - p, from the pole to the object 90 deg - d, and the angle at the pole is H. The law of cosines gives cos z = sin p sin d + cos p cos d cos H. Write cos H = 1 - 2 hav H and cos(p - d) = cos p cos d + sin p sin d: cos z = cos(p - d) - 2 cos p cos d hav H. With cos x = 1 - 2 hav x, hav z = hav(p - d) + cos p cos d hav H. Invert with z = 2 asin(sqrt(hav z)).

## parallactic_angle

- What it calculates: the parallactic angle q (the angle at the object between the direction to the pole and the direction to the zenith).
- Equation: `q = atan2(sin H cos p, sin(p - d) + 2 cos p sin d hav H)`.
- Steps in the code: computes y = sin H cos p and x = sin(p - d) + 2 cos p sin d hav H; when x and y are both zero returns NoValue; returns atan2(y, x).
- Range and errors: hour angle, declination and latitude are checked by `check_sky` (finite, declination and latitude in their ranges); `InvalidInput` otherwise; `NoValue` when the result is not finite or has no direction. Zenith or pole gives NoValue.
- **Derivation**: In the same spherical triangle the sine rule gives sin q sin z = sin H cos p, and the five-part formula gives cos q sin z = sin p cos d - cos p sin d cos H. With cos H = 1 - 2 hav H the second right side is sin(p - d) + 2 cos p sin d hav H. The common factor sin z > 0 drops out of atan2(sin q sin z, cos q sin z).

## hour_angle_at_zenith_distance

- What it calculates: the hour angle H (0 to pi, the setting side is its negative) at which the object has the zenith distance z.
- Equation: `hav H = sin((z + e)/2) sin((z - e)/2) / (cos p cos d)`, e = p - d, `H = 2 asin(sqrt(hav H))`.
- Steps in the code: checks `zenith` in [0, pi] and the other angles; computes hav H; a value below 0 or above 1 gives NoValue (the object never reaches that distance, or is always beyond it); returns 2 asin(sqrt(hav H)).
- Range and errors: `zenith` in [0, pi]; `NoValue` when the object never reaches the distance.
- **Derivation**: Solve hav z = hav e + cos p cos d hav H (see zenith_distance) for hav H: hav H = (hav z - hav e) / (cos p cos d). With hav x = (1 - cos x) / 2, hav z - hav e = (cos e - cos z) / 2 = sin((z + e)/2) sin((z - e)/2).

## zenith_distance_rate

- What it calculates: dz/dH, the rate of change of the zenith distance for each radian of hour angle.
- Equation: `dz/dH = cos p cos d sin(H/2) cos(H/2) / sqrt(hav z (1 - hav z))`.
- Steps in the code: computes hav z as above; when it is 0 returns NoValue (the zenith); returns the quotient.
- Range and errors: hour angle, declination and latitude are checked by `check_sky` (finite, declination and latitude in their ranges); `InvalidInput` otherwise; `NoValue` when the result is not finite or has no direction. At the zenith the rate is undefined.
- **Derivation**: Differentiate hav z = hav e + cos p cos d hav H. d(hav z)/dz = sin(z/2) cos(z/2) = sqrt(hav z (1 - hav z)) and d(hav H)/dH = sin(H/2) cos(H/2). Divide.

## parallactic_angle_rate

- What it calculates: dq/dH, the rate of change of the parallactic angle for each radian of hour angle.
- Equation: `dq/dH = (x y' - y x') / (x^2 + y^2)`, with x, y of parallactic_angle, `y' = cos H cos p`, `x' = 2 cos p sin d sin(H/2) cos(H/2)`.
- Steps in the code: computes x and y; both zero gives NoValue; forms y' and x'; returns the quotient.
- Range and errors: hour angle, declination and latitude are checked by `check_sky` (finite, declination and latitude in their ranges); `InvalidInput` otherwise; `NoValue` when the result is not finite or has no direction.
- **Derivation**: q = atan2(y, x) has the derivative (x y' - y x') / (x^2 + y^2). With y = sin H cos p, y' = cos H cos p, and x = sin(p - d) + 2 cos p sin d hav H, x' = 2 cos p sin d d(hav H)/dH = 2 cos p sin d sin(H/2) cos(H/2).
