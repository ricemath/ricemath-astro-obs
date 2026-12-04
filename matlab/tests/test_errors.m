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

%!test
%! % Given each fixture error kind, when both forms run, then messages and details agree.
%! lines = strsplit(fileread(getenv('RICEMATH_ASTRO_OBS_RESULTS')), '\n');
%! kinds = [];
%! for line = lines
%!     row = strsplit(line{1}, '\t');
%!     if numel(row) == 8 && str2double(row{7}) ~= 0
%!         kinds(end + 1) = mod(str2double(row{7}), 256);
%!     end
%! end
%! assert(unique(kinds), [1, 2]);
%! calls = {@() ricemath.astroobs.airmass_spherical(0.5, 0), ...
%!          @() ricemath.astroobs.langley_fit([1, 1], [1, 2])};
%! for k = 1:numel(calls)
%!     [result, detail] = calls{k}();
%!     assert(isempty(result));
%!     assert(mod(detail.status, 256), k);
%!     assert(~isempty(detail.reason));
%!     try
%!         calls{k}();
%!         error('no error thrown');
%!     catch err
%!         assert(err.identifier, ['ricemath:astroobs:' detail.kind_name]);
%!         assert(err.message, detail.message);
%!     end
%! end
%! assert(detail.status, 2);
%! assert(detail.field, '');
%! assert(detail.message, ['no value: ' detail.reason]);

%!test
%! % Given successful or partly invalid arrays, when two outputs run, then errors are atomic.
%! [result, err] = ricemath.astroobs.airmass_plane_parallel(single([0, 0.5]));
%! assert(isempty(err) && isa(result, 'single'));
%! [result, err] = ricemath.astroobs.airmass_plane_parallel([0, NaN]);
%! assert(isempty(result));
%! assert(err.status, 257);
%! assert(err.field, 'zenith');
%! [result, err] = ricemath.astroobs.version();
%! assert(ischar(result) && isempty(err));
