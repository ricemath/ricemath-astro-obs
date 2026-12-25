# Methods of src/platescale.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source. The focal plane is flat, the lens or mirror is a pinhole camera of focal length f (the distance from the centre of projection to the sensor), and a ray at angle theta from the axis meets the sensor at x = f tan(theta). This is the starting equation of the derivations below.

## plate_scale

- What it calculates: the angle in radians that one unit of length on the sensor covers near the axis (radian per length unit).
- Equation: `p = 1 / f`.
- Steps in the code: checks that `focal_length` is finite and above 0; returns 1 / focal_length (`NoValue` when the result is not finite).
- Range and errors: `InvalidInput` for a focal length that is not finite or not above 0; `NoValue` for a reciprocal that is not finite.
- **Derivation**: From x = f tan(theta) the angle of a point at x is theta = atan(x / f). The derivative is dtheta/dx = (1 / f) / (1 + (x / f)^2) = f / (f^2 + x^2). At x = 0 this is 1 / f. So the plate scale on the axis is 1 / f, and it is exact only in the limit of a small field.

## angular_size

- What it calculates: the angle in radians of a length `size` that is centred on the axis.
- Equation: `theta = 2 atan(size / (2 f))`.
- Steps in the code: checks `size` in [0, MAX] and `focal_length` > 0; returns 2 atan(size / (f + f)).
- Range and errors: `InvalidInput` for a negative or non-finite size or a bad focal length; `NoValue` when the result is not finite.
- **Derivation**: A length s centred on the axis has its two ends at x = -s/2 and x = +s/2. By x = f tan(theta) the end at +s/2 is at theta = atan(s / (2 f)) and the other end at minus that. The angle between the two rays is the sum, 2 atan(s / (2 f)).

## size_from_angle

- What it calculates: the length on the sensor, centred on the axis, that covers an angle.
- Equation: `s = 2 f tan(theta / 2)`.
- Steps in the code: checks `angle` in [0, pi) and `focal_length` > 0; returns 2 f tan(angle / 2).
- Range and errors: `InvalidInput` for an angle outside [0, pi) or a bad focal length; `NoValue` when the result is not finite.
- **Derivation**: Solve theta = 2 atan(s / (2 f)) (see angular_size) for s: tan(theta / 2) = s / (2 f), so s = 2 f tan(theta / 2). The tangent is finite for theta / 2 in [0, pi/2), that is theta in [0, pi).

## focal_plane_angle

- What it calculates: the field angle in radians of a point at a signed distance `offset` from the axis.
- Equation: `theta = atan2(offset, f)`.
- Steps in the code: checks `offset` finite and `focal_length` > 0; returns atan2(offset, focal_length).
- Range and errors: `InvalidInput` for a non-finite offset or a bad focal length; `NoValue` when the result is not finite.
- **Derivation**: In the right triangle with the sides f (along the axis) and x (across), the angle at the centre of projection has tan(theta) = x / f. With f > 0, atan2(x, f) is the one angle in (-pi/2, pi/2) with this tangent, and it keeps the sign of x.

## focal_plane_offset

- What it calculates: the signed distance from the axis at which a field angle lands on the sensor.
- Equation: `x = f tan(theta)`.
- Steps in the code: checks that `angle` is finite with |angle| < pi/2 and `focal_length` > 0; returns focal_length tan(angle).
- Range and errors: `InvalidInput` for an angle that is not finite or has |angle| >= pi/2, or a bad focal length; `NoValue` when the result is not finite.
- **Derivation**: This is the starting equation x = f tan(theta), the inverse of focal_plane_angle.

## diffraction_limit

- What it calculates: the angular radius in radians of the first dark ring of the Airy pattern of a circular aperture.
- Equation: `theta = asin(j11 lambda / (pi D))` with j11 = 3.8317059702075... the first positive zero of the Bessel function J1; the code constant `AIRY_FIRST_ZERO` = j11 / pi = 1.2196698912665045.
- Steps in the code: checks `wavelength` and `aperture` finite and > 0; forms sine = AIRY_FIRST_ZERO (wavelength / aperture) (the ratio first); `NoValue` when the sine is above 1; returns asin(sine).
- Range and errors: `InvalidInput` for a bad wavelength or aperture; `NoValue` when the sine is above 1 or the result is not finite. Wavelength and aperture in one length unit.
- **Derivation**: Start from the Fraunhofer (far field) diffraction integral. For a uniform circular aperture of radius a = D / 2 the amplitude in the direction theta is proportional to the integral over the disc of exp(-i k r sin(theta) cos(phi)) r dr dphi, with k = 2 pi / lambda. The angle integral gives 2 pi J0(k r sin(theta)), and the radial integral of J0(q r) r dr from 0 to a is a J1(q a) / q (from d/dx[x J1(x)] = x J0(x)). So the amplitude is proportional to 2 J1(x) / x with x = k a sin(theta) = pi D sin(theta) / lambda. The intensity is the square. The first dark ring is at the first positive zero of J1, x = j11, so sin(theta) = j11 lambda / (pi D). The number j11 is a mathematical constant; the oracle of this repository computes it with mpmath.besseljzero (see spec/platescale.yaml). No fitted coefficient is used.
