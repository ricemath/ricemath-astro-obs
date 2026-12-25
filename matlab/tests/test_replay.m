function test_replay()
    % test_replay  Replay native fixture results through every public wrapper.
    % Inputs: RICEMATH_ASTRO_OBS_RESULTS names the native R/END results file.
    % Outputs: row and difference counts; errors identify the first ten differences.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_ASTRO_OBS_RESULTS');
    assert(~isempty(path), 'RICEMATH_ASTRO_OBS_RESULTS must name the native fixture results');
    lines = strsplit(strtrim(fileread(path)), '\n');
    source = fileread(fullfile('wasm', 'src', 'lib.rs'));
    table = regexp(source, '(?s)FUNCTION_NAMES.*?= \[(.*?)\];', 'tokens', 'once');
    names = regexp(table{1}, 'c"([a-z_]+)"', 'tokens');
    names = cellfun(@(x) x{1}, names, 'UniformOutput', false);
    seen = false(size(names));
    differences = {};
    rows = 0;
    for k = 1:numel(lines) - 1
        row = strsplit(lines{k}, '\t');
        assert(numel(row), 8, sprintf('bad R line %d', k));
        assert(row{1}, 'R');
        number = str2double(row{3}) + 1;
        name = names{number};
        seen(number) = true;
        rows = rows + 1;
        try
            check_row(row, name);
        catch err
            differences{end + 1} = sprintf('%d %s (%s): %s', k, name, row{4}, err.message);
        end
    end
    fprintf('MATLAB replay: %d rows, %d differences\n', rows, numel(differences));
    for k = 1:min(10, numel(differences))
        fprintf('%s\n', differences{k});
    end
    assert(lines{end}, sprintf('END %d', rows));
    bound = ricemath_astroobs_mex('functions');
    % The dust and spectrum functions are in the C header but not in the native results file.
    extra = setdiff(bound(:), names(:));
    header = fileread(fullfile(fileparts(fileparts(fileparts(mfilename('fullpath')))), ...
                               'capi', 'include', 'ricemath_astroobs.h'));
    for k = 1:numel(extra)
        assert(~isempty(strfind(header, ['rm_astroobs_' extra{k} '('])), ...
               'unknown extra %s', extra{k});
    end
    assert(isempty(setdiff(names(:), bound(:))), 'a native function has no binding');
    % The dust and spectrum functions have text-valued fixture columns and no stream rows.
    streamed = find(strcmp(names, 'dust_extinction_ratio'), 1) - 1;
    missing = names(1:streamed);
    missing = missing(~seen(1:streamed));
    assert(isempty(missing), ['no fixture line for ' strjoin(missing, ', ')]);
    assert(isempty(differences), 'fixture replay differs from native Rust');
end

function check_row(row, name)
    % Decode '-' as absence before parsing any hexadecimal value.
    args = decode_values(row{5});
    want = decode_values(row{6});
    if strcmp(row{2}, 'f32')
        args = single(args);
    else
        assert(row{2}, 'f64');
    end
    if strcmp(name, 'langley_fit')
        n = double(args(1));
        inputs = {args(2:n + 1), args(n + 2:end)};
    elseif strcmp(name, 'ozone_cross_section_interpolated') || ...
           strcmp(name, 'ozone_optical_depth_from_table')
        nx = double(args(1));
        ny = double(args(2));
        inputs = [{args(3:2 + nx), args(3 + nx:2 + nx + ny)}, ...
                  num2cell(args(3 + nx + ny:end))];
    elseif strcmp(name, 'magnitude_total')
        inputs = {args};
    else
        inputs = num2cell(args);
    end
    [got, err] = feval(['ricemath.astroobs.' name], inputs{:});
    if isempty(err)
        assert(str2double(row{7}), 0);
        assert(row{8}, '-');
        if isstruct(got)
            got = [got.slope, got.intercept];
        end
        assert(num2hex(double(got(:))), num2hex(want(:)));
    else
        assert(isempty(got) && isempty(want));
        assert(err.status, str2double(row{7}));
        field = err.field;
        if isempty(field)
            field = '-';
        end
        assert(field, row{8});
        assert(~any(isfield(err, {'expected', 'found', 'index', ...
                                  'expected_value', 'found_value'})));
    end
end

function values = decode_values(text)
    if strcmp(text, '-')
        values = [];
    else
        values = hex2num(char(strsplit(text, ',')))';
    end
end

%!test
%! % Given native results, when all rows run, then status, bits, field and END count match.
%! test_replay();
%!test
%! % Given no results variable, when replay starts, then its diagnostic names the variable.
%! saved = getenv('RICEMATH_ASTRO_OBS_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_ASTRO_OBS_RESULTS', saved));
%! setenv('RICEMATH_ASTRO_OBS_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_ASTRO_OBS_RESULTS');

%!test
%! % Given independent ozone rows, when both lanes run, then oracle bounds and errors agree.
%! for lane = {'', '_f32'}
%!     path = fullfile('tests', 'data', ['ozone' lane{1} '.tsv']);
%!     lines = strsplit(strtrim(fileread(path)), '\n');
%!     for line = lines
%!         if line{1}(1) == '#' || strncmp(line{1}, 'function', 8)
%!             continue;
%!         end
%!         cells = strsplit(line{1}, '\t');
%!         args = {};
%!         for k = 2:5
%!             if strcmp(cells{k}, '-')
%!                 continue;
%!             end
%!             value = str2double(strsplit(cells{k}, ','));
%!             if ~isempty(lane{1})
%!                 value = single(value);
%!             end
%!             args{end + 1} = value;
%!         end
%!         [got, err] = feval(['ricemath.astroobs.' cells{1}], args{:});
%!         if strcmp(cells{6}, '-')
%!             assert(isempty(err));
%!             epsilon = eps('double');
%!             if ~isempty(lane{1})
%!                 epsilon = double(eps('single'));
%!             end
%!             assert(abs(double(got) - str2double(cells{7})) <= ...
%!                    16 * epsilon * str2double(cells{8}));
%!         else
%!             assert(~isempty(err) && isempty(got));
%!         end
%!     end
%! end
