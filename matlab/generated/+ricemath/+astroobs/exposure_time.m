function out = exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)
    % exposure_time  Exposure time (C function rm_astroobs_exposure_time).
    %
    %   out = ricemath.astroobs.exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Units follow the C header; the result is in:
    % the rate time unit.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('exposure_time', snr, source_rate, sky_rate, dark_rate, read_noise, pixels);
end
