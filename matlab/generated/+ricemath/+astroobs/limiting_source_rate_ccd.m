function out = limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)
    % limiting_source_rate_ccd  Limiting source rate ccd (C function rm_astroobs_limiting_source_rate_ccd).
    %
    %   out = ricemath.astroobs.limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels. Units follow the C header: result in electrons per time unit.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('limiting_source_rate_ccd', snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels);
end
