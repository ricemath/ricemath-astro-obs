function out = signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure)
    % signal_to_noise_ccd  Signal to noise ccd (C function rm_astroobs_signal_to_noise_ccd).
    %
    %   out = ricemath.astroobs.signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure)
    %
    % Inputs: real double or single arrays; a scalar is broadcast and the shape of an
    % array is kept. Names: source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure. Units follow the C header: result in dimensionless.
    % Outputs: out has the shape of the inputs; single input gives single output.
    % Errors: a C status throws ricemath:astroobs:<kind name> with the detail text.
    %
    % Copyright (c) 2026 Kevin J. Rice

    out = ricemath_astroobs_call('signal_to_noise_ccd', source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure);
end
