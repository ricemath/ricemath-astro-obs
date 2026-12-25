function varargout = stellar_colour_excess(nebular_colour_excess, stellar_to_nebular)
    % stellar_colour_excess  Stellar colour excess (C: rm_astroobs_stellar_colour_excess).
    % Usage: out = ricemath.astroobs.stellar_colour_excess(nebular_colour_excess, stellar_to_nebular)
    % Inputs: real double/single arrays; scalars broadcast, keeping shape. Angles are radians; other units follow the C header.
    % Outputs: Result: magnitudes.; single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [varargout{1:nargout}] = ricemath_astroobs_call('stellar_colour_excess', nebular_colour_excess, stellar_to_nebular);
end
