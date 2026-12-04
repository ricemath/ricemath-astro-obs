function [out, err] = langley_fit(airmass, magnitude)
    % langley_fit  Langley fit (C: rm_astroobs_langley_fit).
    % Usage: out = ricemath.astroobs.langley_fit(airmass, magnitude)
    % Inputs: real full double/single row or column vectors; no scalar broadcast. Angles are radians; other units follow the C header.
    % Outputs: scalar struct with slope (mag/airmass) and intercept (mag); single input gives single output.
    % Errors: ricemath:astroobs:<kind name>, with the C error detail text.
    % Copyright (c) 2026 Kevin J. Rice

    [out, err] = ricemath_astroobs_call(nargout, 'langley_fit', airmass, magnitude);
end
