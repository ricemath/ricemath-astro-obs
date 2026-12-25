function test_airmass_formulas()
    % test_airmass_formulas  The six interpolative air mass formulas against the reference table.
    % Run the %!test blocks with run_tests.m.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the reference table, when each row is evaluated, then double and single results agree.
%! lines = strsplit(fileread('tests/data/airmass_formulas.tsv'), "\n");
%! rows = 0;
%! for k = 1:numel(lines)
%!     line = lines{k};
%!     if isempty(line) || line(1) == '#'
%!         continue
%!     end
%!     row = strsplit(line, "\t");
%!     z = str2double(row{2}) * pi / 180;
%!     want = str2double(row{3});
%!     got = ricemath.astroobs.(row{1})(z);
%!     assert(abs(got - want) <= 1e-12 * max(abs(want), 1));
%!     got32 = ricemath.astroobs.(row{1})(single(z));
%!     assert(class(got32), 'single');
%!     assert(abs(double(got32) - want) <= 1e-4 * max(abs(want), 1));
%!     rows = rows + 1;
%! end
%! assert(rows, 111);

%!test
%! % Given a zenith that is not finite, when called with two outputs, then the detail names zenith.
%! [result, err] = ricemath.astroobs.airmass_hardie(NaN);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'zenith');
