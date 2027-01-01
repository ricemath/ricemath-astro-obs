function test_language_gaps()
    % test_language_gaps  Settings aliases, metadata and measured settings calls.
    % Run the %!test blocks with run_tests.m.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the C key table, when queried through settings, then defaults and bounds agree.
%! [~, s] = ricemath_astroobs_settings('default', []);
%! count = ricemath_astroobs_settings('key_count', []);
%! alignment = ricemath_astroobs_settings('align', []);
%! assert(count > 0 && count == fix(count));
%! assert(alignment > 0 && log2(alignment) == fix(log2(alignment)));
%! keys = {};
%! for index = 0:count - 1
%!   item = ricemath_astroobs_settings('info', [], index);
%!   assert(~isempty(item.key) && ~isempty(item.text));
%!   assert(~any(strcmp(keys, item.key)));
%!   keys{end + 1} = item.key;
%!   if item.kind == 0
%!     assert(ricemath_astroobs_settings('get', s, item.key), item.default_value);
%!     assert(item.default_value >= item.min && item.default_value <= item.max);
%!   else
%!     assert(ricemath_astroobs_settings('get_named', s, item.key), item.default_name);
%!   end
%! end
%! for index = [-1, 0.5, NaN, Inf, count]
%!   try
%!     ricemath_astroobs_settings('info', [], index);
%!     error('accepted invalid index');
%!   catch err
%!     assert(strncmp(err.identifier, 'ricemath:astroobs:', 18));
%!   end
%! end

%!test
%! % Given spectrum reference rows, when the settings form runs, then it replays each formula.
%! lines = strsplit(fileread(fullfile('tests', 'data', 'spectrum.tsv')), "\n");
%! for k = 3:numel(lines)
%!   if isempty(lines{k})
%!     continue
%!   end
%!   row = strsplit(lines{k}, "\t");
%!   name = row{1};
%!   [~, s] = ricemath_astroobs_settings('default', []);
%!   if any(strcmp(name, {'air_refractivity', 'air_wavelength_from_vacuum', ...
%!                        'vacuum_wavelength_from_air'}))
%!     short = {'ciddor', 'peck', 'edlen', 'iugg'};
%!     full = {'ciddor1996', 'peck_reeder1972', 'edlen1953', 'iugg1999'};
%!     set_name = full{find(strcmp(short, row{2}), 1)};
%!     [~, s] = ricemath_astroobs_settings('set_named', s, 'air_index', set_name);
%!     args = {str2double(row{3})};
%!   elseif any(strcmp(name, {'velocity_from_redshift', 'redshift_from_velocity', ...
%!                            'velocity_from_wavelength'}))
%!     [~, s] = ricemath_astroobs_settings('set_named', s, 'velocity_convention', row{2});
%!     args = {str2double(row{3})};
%!     if strcmp(name, 'velocity_from_wavelength')
%!       args{2} = str2double(row{4});
%!     end
%!   else
%!     continue
%!   end
%!   got = ricemath_astroobs_settings('with', s, name, args{:});
%!   want = str2double(row{6});
%!   assert(abs(got - want) <= 1e-10 * max(abs(want), 1), name);
%! end

%!test
%! % Given native fixture inputs, when default settings run, then the plain results agree.
%! lines = strsplit(fileread(getenv('RICEMATH_ASTRO_OBS_RESULTS')), "\n");
%! names = {'ab_magnitude', 'flux_density_from_ab', 'st_magnitude', 'flux_density_from_st', ...
%!          'rayleigh_optical_depth', 'dawes_limit', 'seeing_fwhm_fried', 'seeing_fwhm_power'};
%! numbers = [23, 24, 25, 26, 41, 53, 54, 55];
%! [~, s] = ricemath_astroobs_settings('default', []);
%! for k = 1:numel(names)
%!   prefix = sprintf('R\tf64\t%d\t', numbers(k));
%!   rows = lines(strncmp(lines, prefix, numel(prefix)));
%!   assert(~isempty(rows));
%!   for j = 1:numel(rows)
%!     row = strsplit(rows{j}, "\t");
%!     if str2double(row{7}) ~= 0
%!       continue
%!     end
%!     values = hex2num(char(strsplit(row{5}, ',')))';
%!     args = num2cell(values);
%!     got = ricemath_astroobs_settings('with', s, names{k}, args{:});
%!     want = hex2num(char(strsplit(row{6}, ',')));
%!     assert(abs(got - want) <= 1e-12 * max(abs(want), realmin()), names{k});
%!   end
%! end

%!test
%! % Given data inputs and zero setting errors, when measured calls run, then both forms agree.
%! lines = strsplit(fileread(fullfile('tests', 'data', 'spectrum.tsv')), "\n");
%! row = strsplit(lines{3}, "\t");
%! wavelength = str2double(row{3}) / 10000;
%! excess = struct('value', wavelength, 'std_dev', wavelength / 100);
%! [~, s] = ricemath_astroobs_settings('default', []);
%! [~, s] = ricemath_astroobs_settings('set', s, 'dust_curve.r_v_sd', 0);
%! [~, s] = ricemath_astroobs_settings('set', s, 'stellar_to_nebular_sd', 0);
%! names = {'dust_extinction_magnitude', 'stellar_colour_excess'};
%! for k = 1:2
%!   args = {names{k}};
%!   if k == 1
%!     args{end + 1} = wavelength;
%!     coefficient = ricemath_astroobs_settings('with', s, ...
%!                                           'dust_extinction_coefficient', wavelength);
%!   else
%!     coefficient = ricemath_astroobs_settings('get', s, 'stellar_to_nebular');
%!   end
%!   if k == 1
%!     r_v = ricemath_astroobs_settings('get', s, 'dust_curve.r_v');
%!     ratio = ricemath_astroobs_settings('with', s, 'dust_extinction_ratio', wavelength);
%!     assert(coefficient, ratio * r_v, 1e-12);
%!   end
%!   nominal = ricemath_astroobs_settings('with', s, args{:}, excess.value);
%!   u = ricemath_astroobs_settings('with_u', s, args{:}, excess);
%!   p = ricemath_astroobs_settings('with_propagate', s, args{:}, excess);
%!   assert(num2hex(u.value), num2hex(nominal));
%!   assert(num2hex(p.value), num2hex(nominal));
%!   assert(u.std_dev, abs(coefficient) * excess.std_dev, 1e-12);
%!   assert(p.std_dev, u.std_dev, 1e-12);
%!   assert(p.gradient, coefficient, 1e-12);
%!   assert(isempty(fieldnames(p.unavailable)));
%!   bad = struct('value', excess.value, 'std_dev', -1);
%!   for op = {'with_u', 'with_propagate'}
%!     try
%!       ricemath_astroobs_settings(op{1}, s, args{:}, bad);
%!       error('accepted negative deviation');
%!     catch err
%!       assert(err.identifier, 'ricemath:astroobs:invalid_input');
%!     end
%!   end
%! end

%!test
%! % Given nonzero setting errors, when either measured form runs, then calibration error adds.
%! lines = strsplit(fileread(fullfile('tests', 'data', 'spectrum.tsv')), "\n");
%! row = strsplit(lines{3}, "\t");
%! value = str2double(row{3}) / 10000;
%! input = struct('value', value, 'std_dev', value / 100);
%! [~, s] = ricemath_astroobs_settings('default', []);
%! names = {'dust_extinction_magnitude', 'stellar_colour_excess'};
%! for k = 1:2
%!   args = {names{k}};
%!   if k == 1
%!     args{end + 1} = value;
%!     key = 'dust_curve.r_v_sd';
%!     r_v = ricemath_astroobs_settings('get', s, 'dust_curve.r_v');
%!     [~, up] = ricemath_astroobs_settings('set', s, 'dust_curve.r_v', r_v + 1);
%!     a = ricemath_astroobs_settings('with', s, 'dust_extinction_coefficient', value);
%!     b = ricemath_astroobs_settings('with', up, 'dust_extinction_coefficient', value);
%!     slope = b - a;
%!   else
%!     key = 'stellar_to_nebular_sd';
%!     slope = 1;
%!   end
%!   sd = ricemath_astroobs_settings('get', s, key);
%!   [~, exact] = ricemath_astroobs_settings('set', s, key, 0);
%!   baseline = ricemath_astroobs_settings('with_u', exact, args{:}, input);
%!   for op = {'with_u', 'with_propagate'}
%!     got = ricemath_astroobs_settings(op{1}, s, args{:}, input);
%!     want = hypot(baseline.std_dev, value * slope * sd);
%!     assert(got.std_dev, want, 1e-12);
%!     assert(num2hex(got.value), num2hex(baseline.value));
%!     for bad_sd = [NaN, Inf, -Inf]
%!       try
%!         bad = struct('value', value, 'std_dev', bad_sd);
%!         ricemath_astroobs_settings(op{1}, s, args{:}, bad);
%!         error('accepted nonfinite deviation');
%!       catch err
%!         assert(err.identifier, 'ricemath:astroobs:invalid_input');
%!       end
%!     end
%!   end
%!   assert(ricemath_astroobs_settings('get', s, key), sd);
%! end
