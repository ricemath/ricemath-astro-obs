function out = limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)
    % limiting_source_rate  Limiting source rate (C function rm_astroobs_limiting_source_rate).
    %
    %   out = ricemath.astroobs.limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: snr, exposure, sky_rate, dark_rate, read_noise, pixels. Units follow the C header: result in electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('limiting_source_rate', snr, exposure, sky_rate, dark_rate, read_noise, pixels);
end
