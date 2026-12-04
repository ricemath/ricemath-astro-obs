function out = exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)
    % exposure_time_ccd  Exposure time ccd (C function rm_astroobs_exposure_time_ccd).
    %
    %   out = ricemath.astroobs.exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels. Units follow the C header: result in the rate time unit.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('exposure_time_ccd', snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels);
end
