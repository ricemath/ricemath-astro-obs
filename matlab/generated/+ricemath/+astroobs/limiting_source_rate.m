function varargout = limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)
    % limiting_source_rate  Limiting source rate (C: rm_astroobs_limiting_source_rate).
    % Usage: out = ricemath.astroobs.limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('limiting_source_rate', snr, exposure, sky_rate, dark_rate, read_noise, pixels);
end
