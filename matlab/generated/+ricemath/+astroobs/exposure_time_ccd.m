function out = exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)
    % exposure_time_ccd  Exposure time ccd (C: rm_astroobs_exposure_time_ccd).
    % Usage: out = ricemath.astroobs.exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels)
    % Inputs: real double or single arrays; scalars broadcast and keep array shape. Angles are radians; other units follow the C header.
    % Outputs: Result: the rate time unit.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('exposure_time_ccd', snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels);
end
