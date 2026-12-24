function varargout = exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)
    % exposure_time  Exposure time (C: rm_astroobs_exposure_time).
    % Usage: out = ricemath.astroobs.exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel).; single input gives single output.
    % Measured: pass a scalar struct with value and std_dev for any input;
    % the output is then a struct with value, std_dev, gradient and unavailable.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('exposure_time', snr, source_rate, sky_rate, dark_rate, read_noise, pixels);
end
