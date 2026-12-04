function test_part1()
    % test_part1  Tests of the generated wrappers and the MEX gateway (part 1).
    %
    % Run by run_tests.m through test(); the %!test blocks below are the tests. Expected bits
    % come from one native Rust run: the file named by RICEMATH_ASTRO_OBS_RESULTS (the gate
    % writes it with the fixture_results example). Both lanes store the bits of a double.
    %
    % Copyright (c) 2026 Kevin J. Rice
end

%!function row = rust_row(number, lane, want_ok)
%!    lines = strsplit(fileread(getenv('RICEMATH_ASTRO_OBS_RESULTS')), "\n");
%!    prefix = sprintf('R\t%s\t%d\t', lane, number);
%!    row = {};
%!    for k = 1:numel(lines)
%!        if strncmp(lines{k}, prefix, numel(prefix))
%!            fields = strsplit(lines{k}, "\t");
%!            if (str2double(fields{7}) == 0) == want_ok
%!                row = fields;
%!                return;
%!            end
%!        end
%!    end
%!    error('no Rust row for function %d', number);
%!endfunction

%!function value = from_bits(hex)
%!    value = typecast(uint32([hex2dec(hex(9:16)), hex2dec(hex(1:8))]), 'double');
%!endfunction

%!function args = row_args(row, lane)
%!    parts = strsplit(row{5}, ',');
%!    args = cell(1, numel(parts));
%!    for k = 1:numel(parts)
%!        args{k} = from_bits(parts{k});
%!        if strcmp(lane, 'f32')
%!            args{k} = single(args{k});
%!        end
%!    end
%!endfunction

%!function check_bits(name, number)
%!    lanes = {'f64', 'f32'};
%!    for k = 1:2
%!        row = rust_row(number, lanes{k}, true);
%!        got = feval(['ricemath.astroobs.' name], row_args(row, lanes{k}){:});
%!        assert(strcmp(class(got), strrep(strrep(lanes{k}, 'f64', 'double'), 'f32', 'single')));
%!        assert(typecast(double(got), 'uint32'), typecast(from_bits(row{6}), 'uint32'));
%!    end
%!endfunction

%!test
%! % Given three functions of different modules, when called, then the bits equal the Rust bits.
%! check_bits('airmass_plane_parallel', 0);
%! check_bits('observed_magnitude', 10);
%! check_bits('signal_to_noise', 35);

%!test
%! % Given an array input, when called, then the shape is kept and a scalar is broadcast.
%! out = ricemath.astroobs.airmass_plane_parallel(zeros(2, 3, 2));
%! assert(size(out), [2, 3, 2]);
%! out = ricemath.astroobs.observed_magnitude(10 * ones(2, 3), 0.2, 1.5);
%! assert(size(out), [2, 3]);
%! assert(size(ricemath.astroobs.airmass_plane_parallel(zeros(0, 3))), [0, 3]);

%!test
%! % Given inputs of different sizes, when called, then ricemath:astroobs:size is thrown.
%! try
%!     ricemath.astroobs.observed_magnitude(ones(2, 2), ones(3, 1), 1);
%!     error('no error thrown');
%! catch err
%!     assert(err.identifier, 'ricemath:astroobs:size');
%! end

%!test
%! % Given an invalid input from the Rust rows, when called, then its kind identifier is thrown.
%! row = rust_row(0, 'f64', false);
%! kinds = {'invalid_input', 'no_value', 'null_pointer', 'panic', 'unknown_error'};
%! id = ['ricemath:astroobs:' kinds{mod(str2double(row{7}), 256)}];
%! args = row_args(row, 'f64');
%! try
%!     ricemath.astroobs.airmass_plane_parallel(args{:});
%!     error('no error thrown');
%! catch err
%!     assert(err.identifier, id);
%! end

%!test
%! % Given the crate manifest, when version is called, then the text equals its version.
%! manifest = fileread(fullfile(pwd, 'Cargo.toml'));
%! want = regexp(manifest, 'version\s*=\s*"([^"]+)"', 'tokens', 'once'){1};
%! assert(ricemath.astroobs.version(), want);

%!test
%! % Given the generator list, when each name is looked up, then a wrapper exists.
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing), "\n");
%! assert(numel(names) > 40);
%! for k = 1:numel(names)
%!     file = fullfile(pwd, 'matlab', 'generated', '+ricemath', '+astroobs', [names{k} '.m']);
%!     assert(exist(file, 'file'), 2, names{k});
%! end
