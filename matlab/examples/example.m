% example  Typical calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice
airmass = ricemath.astroobs.airmass_spherical(1.2, 6371 / 8.4);
fprintf('airmass: %.12g\n', airmass);
observed = ricemath.astroobs.observed_magnitude(12, 0.2, airmass);
fprintf('observed magnitude: %.12g\n', observed);
fit = ricemath.astroobs.langley_fit([1, 2, 3], [10.15, 10.3, 10.45]);
fprintf('Langley fit: slope %.12g intercept %.12g\n', fit.slope, fit.intercept);
exposure = ricemath.astroobs.exposure_time(20, 100, 5, 0.1, 3, 9);
fprintf('exposure: %.12g\n', exposure);
scale = ricemath.astroobs.plate_scale(single(1000));
fprintf('plate scale (single): %.12g\n', scale);
[result, err] = ricemath.astroobs.airmass_spherical(0.5, 0);
fprintf('error: %.12g %s %s (empty result: %.12g)\n', ...
        err.status, err.kind_name, err.field, isempty(result));
