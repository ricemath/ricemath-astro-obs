function test_measured()
    % test_measured  Measured scalar structs: plain calls, references, errors and warnings.
    % Run the %!test blocks with run_tests.m.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function result = reference_rows()
%!    lines = strsplit(fileread(fullfile(pwd, 'tests', 'data', 'uncertain_reference.tsv')), "\n");
%!    result = {};
%!    for line = lines
%!        if ~isempty(line{1}) && line{1}(1) ~= '#'
%!            result{end + 1} = strsplit(line{1}, "\t", 'CollapseDelimiters', false);
%!        end
%!    end
%!endfunction
%!function result = measured_args(values, deviations)
%!    result = cell(1, numel(values));
%!    for k = 1:numel(values)
%!        if isnan(deviations(k))
%!            result{k} = values(k);
%!        else
%!            result{k} = struct('value', values(k), 'std_dev', deviations(k));
%!        end
%!    end
%!endfunction
%!function fail(code, text)
%!    try
%!        eval(code);
%!    catch err
%!        assert(~isempty(strfind(err.message, text)), err.message);
%!        return
%!    end
%!    error('no error: %s', code);
%!endfunction
%!test
%! % Given plain numbers and invalid plain inputs, when called, then types, bits and errors stay.
%! plain = ricemath.astroobs.observed_magnitude(10, 0.2, 1.5);
%! assert(class(plain), 'double');
%! assert(isnumeric(plain));
%! assert(class(ricemath.astroobs.observed_magnitude(single(10), 0.2, 1.5)), 'single');
%! try
%!     ricemath.astroobs.airmass_spherical(0.5, 0);
%!     error('no error');
%! catch err
%!     assert(err.identifier, 'ricemath:astroobs:invalid_input');
%! end
%!test
%! % Given the reference file and mixed measured arguments, then bits, std_dev and gradient agree.
%! rows = reference_rows();
%! assert(numel(rows) > 50);
%! warning('off', 'ricemath:astroobs:near_limit');
%! for r = 1:numel(rows)
%!     row = rows{r};
%!     name = row{1};
%!     count = str2double(row{2});
%!     v = str2double(row(3:2 + count));
%!     g = str2double(row(11:10 + count));
%!     g(isnan(g)) = 0;
%!     sds = NaN(1, count);
%!     for k = 1:2:count
%!         sds(k) = 1e-6 * (1 + abs(v(k)));
%!     end
%!     fn = str2func(['ricemath.astroobs.' name]);
%!     plain = fn(num2cell(v){:});
%!     got = fn(measured_args(v, sds){:});
%!     assert(typecast(got.value, 'uint64'), typecast(plain, 'uint64'), name);
%!     assert(numel(got.gradient), count);
%!     scale = max([1, abs(g)]);
%!     assert(all(abs(got.gradient - g) <= 1e-9 * abs(g) + 1e-12 * scale), name);
%!     sds(isnan(sds)) = 0;
%!     want = sqrt(sum((g .* sds) .^ 2));
%!     assert(abs(got.std_dev - want) <= 1e-8 * want + 1e-300, name);
%!     exact = fn(measured_args(v, zeros(1, count)){:});
%!     assert(exact.std_dev, 0);
%!     assert(typecast(exact.value, 'uint64'), typecast(plain, 'uint64'));
%! end
%!test
%! % Given struct arrays, bad deviations and bad nominal points, then each error names its reason.
%! try
%!     ricemath.astroobs.observed_magnitude(struct('value', {1, 2}, 'std_dev', 0), 0.2, 1);
%!     error('no error');
%! catch err
%!     assert(err.identifier, 'ricemath:astroobs:type');
%!     assert(~isempty(strfind(err.message, 'scalar struct')));
%! end
%! bad = {-1, Inf, -Inf, NaN};
%! for k = 1:numel(bad)
%!     [result, detail] = ricemath.astroobs.observed_magnitude( ...
%!         struct('value', 10, 'std_dev', bad{k}), 0.2, 1);
%!     assert(isempty(result));
%!     assert(detail.field, 'std_dev');
%! end
%! [result, detail] = ricemath.astroobs.airmass_spherical(struct('value', 0.5, 'std_dev', 0.01), 0);
%! assert(isempty(result));
%! assert(detail.field, 'radius_ratio');
%! assert(detail.reason, 'must be finite and greater than 0');
%! fail("ricemath.astroobs.observed_magnitude(struct('value', 1), 0.2, 1)", 'scalar struct');
%! bad_dev = "struct('value', 1, 'std_dev', [1 2])";
%! fail(['ricemath.astroobs.observed_magnitude(' bad_dev ', 0.2, 1)'], 'std_dev');
%!test
%! % Given an interval that leaves the input range, then the result is full and a warning is given.
%! lastwarn('');
%! warning('on', 'ricemath:astroobs:near_limit');
%! result = ricemath.astroobs.airmass_plane_parallel(struct('value', 1.4, 'std_dev', 0.1));
%! [message, id] = lastwarn();
%! assert(id, 'ricemath:astroobs:near_limit');
%! assert(~isempty(strfind(message, 'zenith')));
%! assert(isfinite(result.std_dev));
%! assert(isempty(fieldnames(result.unavailable)));
%!test
%! % Given a single input, then value, std_dev and gradient are single.
%! third = struct('value', 1.5, 'std_dev', 0.1);
%! result = ricemath.astroobs.observed_magnitude(single(10), 0.2, third);
%! assert(class(result.value), 'single');
%! assert(class(result.std_dev), 'single');
%! assert(class(result.gradient), 'single');
%!test
%! % Given a function outside the measured scope, then a measured struct is a type error.
%! try
%!     ricemath.astroobs.langley_fit(struct('value', 1, 'std_dev', 0), [1, 2]);
%!     error('no error');
%! catch err
%!     assert(err.identifier, 'ricemath:astroobs:type');
%! end
%!test
%! % Given an input near its limit, then MATLAB warns near_limit and gives a full gradient.
%! lastwarn('');
%! warning('on', 'ricemath:astroobs:near_limit');
%! result = ricemath.astroobs.refraction_from_true(1, struct('value', 1.0001, 'std_dev', 1e-3));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:astroobs:near_limit');
%! assert(numel(result.gradient), 2);
%! assert(all(isfinite(result.gradient)));
%! assert(isfinite(result.std_dev));
%! assert(result.std_dev >= 0);
%! assert(isempty(fieldnames(result.unavailable)));
%!test
%! % Given a seam at a clamp, then the core reason is raised or the jump outputs are NaN.
%! warning('off', 'ricemath:astroobs:near_limit');
%! try
%!     result = ricemath.astroobs.zenith_distance(struct('value', pi, 'std_dev', 1e-9), -0.3, 0.3);
%! catch err
%!     assert(~isempty(strfind(err.message, 'no single slope')), err.message);
%!     return
%! end
%! assert(isfinite(result.value));
%! if isempty(fieldnames(result.unavailable))
%!     assert(isfinite(result.std_dev));
%! else
%!     assert(isnan(result.std_dev));
%!     assert(all(isnan(result.gradient)));
%!     assert(ischar(result.unavailable.std_dev));
%! end
%!test
%! % Given the docs page, then plain usage comes first and the measured section explains the calls.
%! text = fileread(fullfile(pwd, 'docs', 'matlab.md'));
%! plain = strfind(text, '## Quick start');
%! measured = strfind(text, '## Measured inputs');
%! assert(~isempty(plain) && ~isempty(measured) && plain(1) < measured(1));
%! assert(isempty(strfind(lower(text(1:plain(1))), 'uncertain')));
%! assert(~isempty(strfind(text, 'cannot be recognized')));
