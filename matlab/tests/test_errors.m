function test_errors()
    % test_errors  Error forms of the public MATLAB wrappers.
    % Run the %!test blocks with run_tests.m.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid input, when two outputs are requested, then details replace a throw.
%! [result, err] = ricemath.astroobs.airmass_spherical(0.5, 0);
%! assert(isempty(result));
%! assert(err.status, 513);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'radius_ratio');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input radius_ratio: must be finite and greater than 0');
%! assert(~isfield(err, 'expected'));
%! assert(~isfield(err, 'found'));
%! assert(~isfield(err, 'index'));
%! assert(~isfield(err, 'expected_value'));
%! assert(~isfield(err, 'found_value'));
