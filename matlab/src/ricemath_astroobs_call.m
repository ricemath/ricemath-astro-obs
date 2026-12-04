function out = ricemath_astroobs_call(name, varargin)
    % ricemath_astroobs_call  Call one function of the MEX gateway by name.
    %   out = ricemath_astroobs_call(name, x1, ..., xn)
    % A plain function on the path (not in a private folder: Octave does not find private
    % functions of a namespace folder). The wrappers of ricemath.astroobs call it.
    % Inputs: name, a char row; real double or single arrays. Outputs: the result array.
    % Slice functions take vectors without broadcasting; langley_fit returns a scalar struct
    % with slope and intercept fields. Any single input selects single precision.
    % Errors: ricemath:astroobs:<kind name> from the C library status.
    % Copyright (c) 2026 Kevin J. Rice
    out = ricemath_astroobs_mex(name, varargin{:});
end
