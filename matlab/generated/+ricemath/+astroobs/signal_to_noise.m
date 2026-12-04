function out = signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure)
    % signal_to_noise  Signal to noise (C function rm_astroobs_signal_to_noise).
    %
    %   out = ricemath.astroobs.signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: source_rate, sky_rate, dark_rate, read_noise, pixels, exposure. Units follow the C header: result in dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit).
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('signal_to_noise', source_rate, sky_rate, dark_rate, read_noise, pixels, exposure);
end
