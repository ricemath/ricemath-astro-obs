function test_settings()
    % test_settings  Settings: config cases, order of the sources and a changed setting.
    % Run the %!test blocks with run_tests.m.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given accepted text, when applied and written, then the written text applied again is equal.
%! good = {["astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n", ...
%!          "  dust_curve.r_v_sd: 0.80\n  stellar_to_nebular: 0.44\n", ...
%!          "  velocity_convention: radio\n  ab_zero_point: 48.60\n"], ...
%!         "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n", "", ...
%!         "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n"};
%! for k = 1:numel(good)
%!   [~, a] = ricemath_astroobs_settings('default', []);
%!   [~, a] = ricemath_astroobs_settings('apply_yaml', a, good{k});
%!   ricemath_astroobs_settings('validate', a);
%!   [~, b] = ricemath_astroobs_settings('default', []);
%!   [~, b] = ricemath_astroobs_settings('apply_yaml', b, ricemath_astroobs_settings('yaml', a));
%!   assert(ricemath_astroobs_settings('yaml', b), ricemath_astroobs_settings('yaml', a));
%!   assert(ricemath_astroobs_settings('fingerprint', b), ...
%!          ricemath_astroobs_settings('fingerprint', a));
%! end

%!test
%! % Given refused text, when applied, then the error has the key and the line.
%! bad = {"astroobs:\n  no_such_key: 1\n", 2; "astroobs:\n  ab_zero_point: abc\n", 2; ...
%!        "astroobs:\n  ab_zero_point: 70\n", 2; ...
%!        "astroobs:\n  ab_zero_point: 1\n  ab_zero_point: 2\n", 3};
%! for k = 1:rows(bad)
%!   [~, a] = ricemath_astroobs_settings('default', []);
%!   try
%!     ricemath_astroobs_settings('apply_yaml', a, bad{k, 1});
%!     error('accepted');
%!   catch err
%!     assert(strcmp(err.identifier, 'ricemath:astroobs:invalid_input'));
%!     assert(~isempty(strfind(err.message, sprintf('(line %d)', bad{k, 2}))));
%!   end
%! end

%!test
%! % Given a file, the environment and a program call, then the later layer wins.
%! path = [tempname() '.yml'];
%! fid = fopen(path, 'w');
%! fputs(fid, "astroobs:\n  dawes_coefficient: 100\n  seeing_fried_factor: 0.9\n");
%! fclose(fid);
%! s = ricemath_astroobs_settings_load('file', path);
%! assert(ricemath_astroobs_settings('get', s, 'dawes_coefficient'), 100);
%! name = 'RICEMATH_ASTROOBS_DAWES_COEFFICIENT';
%! [~, s] = ricemath_astroobs_settings('apply_env_var', s, name, '110', 'layer:environment');
%! assert(ricemath_astroobs_settings('get', s, 'dawes_coefficient'), 110);
%! assert(ricemath_astroobs_settings('get', s, 'seeing_fried_factor'), 0.9);
%! table = ricemath_astroobs_settings_load('describe', s);
%! assert(table.dawes_coefficient.source, 'environment');
%! assert(table.seeing_fried_factor.source, 'file');
%! [~, s] = ricemath_astroobs_settings('set', s, 'dawes_coefficient', 120);
%! assert(ricemath_astroobs_settings('get', s, 'dawes_coefficient'), 120);
%! [~, s] = ricemath_astroobs_settings('set_named', s, 'velocity_convention', 'radio');
%! assert(ricemath_astroobs_settings('get_named', s, 'velocity_convention'), 'radio');
%! setenv('RICEMATH_CONFIG', path);
%! setenv('RICEMATH_ASTROOBS_DAWES_COEFFICIENT', '105');
%! p = ricemath_astroobs_settings_load('process');
%! assert(ricemath_astroobs_settings('get', p, 'dawes_coefficient'), 105);
%! unsetenv('RICEMATH_CONFIG');
%! unsetenv('RICEMATH_ASTROOBS_DAWES_COEFFICIENT');

%!test
%! % Given a changed setting, when dawes_limit runs with the settings, then the result changes.
%! [~, d] = ricemath_astroobs_settings('default', []);
%! plain = ricemath.astroobs.dawes_limit(100);
%! assert(ricemath_astroobs_settings('with', d, 'dawes_limit', 100), plain);
%! [~, c] = ricemath_astroobs_settings('set', d, 'dawes_coefficient', 120);
%! base = ricemath_astroobs_settings('get', d, 'dawes_coefficient');
%! assert(ricemath_astroobs_settings('with', c, 'dawes_limit', 100), ...
%!        ricemath.astroobs.dawes_limit(100) * 120 / base);
%! assert(ricemath_astroobs_settings('get', d, 'dawes_coefficient'), base);
