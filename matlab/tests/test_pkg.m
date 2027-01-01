function test_pkg(folder)
    % test_pkg  Build and install only in a temporary package prefix.
    % Inputs: optional temporary folder for the isolated Octave process.
    % Outputs: none. Errors: assertions or package manager failures.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        expression = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                             fullfile(root, 'matlab', 'tests'), folder);
        command = sprintf(['XDG_CONFIG_HOME="%s" octave --no-gui --no-window-system ' ...
                           '--norc --quiet --eval "%s"'], folder, expression);
        [status, output] = system(command);
        assert(status == 0, '%s', output);
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_astroobs_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(numel(dir(fullfile(folder, 'build'))), 3);
    unpacked = fullfile(folder, 'unpacked');
    untar(archive, unpacked);
    staged = fullfile(unpacked, ['ricemath-astroobs-' ricemath.astroobs.version()]);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(staged, license{1})), ...
               fileread(fullfile(root, license{1})));
    end
    assert(fileread(fullfile(staged, 'DESCRIPTION')), ...
           fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION')));
    index = fileread(fullfile(staged, 'INDEX'));
    for wrapper = dir(fullfile(root, 'matlab', 'generated', '+ricemath', '+astroobs', '*.m'))'
        [~, name] = fileparts(wrapper.name);
        assert(~isempty(strfind(index, ['  ricemath.astroobs.' name sprintf('\n')])));
    end
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_astroobs_mex ricemath_astroobs_call ricemath_astroobs_settings_mex;
    pkg('load', 'ricemath-astroobs');
    assert(strncmp(which('ricemath_astroobs_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath_astroobs_call'), folder, numel(folder)));
    assert(strncmp(which('ricemath.astroobs.airmass_plane_parallel'), folder, numel(folder)));
    assert(ricemath.astroobs.airmass_plane_parallel(0), 1);
    assert(ricemath.astroobs.airmass_plane_parallel(single(0)), single(1));
    [~, settings] = ricemath_astroobs_settings('default', []);
    assert(strncmp(which('ricemath_astroobs_settings_mex'), folder, numel(folder)));
    count = ricemath_astroobs_settings('key_count', []);
    assert(count > 0);
    item = ricemath_astroobs_settings('info', [], 0);
    assert(~isempty(item.key));
    measured = ricemath_astroobs_settings('with_u', settings, 'stellar_colour_excess', 0);
    assert(measured.value, 0);
    pkg('unload', 'ricemath-astroobs');
    pkg('uninstall', '-local', 'ricemath-astroobs');
    assert(isempty(pkg('list', 'ricemath-astroobs')));
end

%!test
%! % Given a built MEX, when packaged and installed, then calls work from a temporary prefix.
%! test_pkg();

%!test
%! % Given the checkout as output, when building, then the builder rejects a tree write.
%! previous_path = path();
%! cleanup = onCleanup(@() path(previous_path));
%! addpath(fullfile(pwd, 'matlab', 'pkg'));
%! fail('build_pkg(pwd, which("ricemath_astroobs_mex"))', 'outside the checkout');

%!test
%! % Given an output symlink into the checkout, when building, then no directory is created.
%! previous_path = path();
%! cleanup_path = onCleanup(@() path(previous_path));
%! addpath(fullfile(pwd, 'matlab', 'pkg'));
%! folder = tempname();
%! mkdir(folder);
%! cleanup = onCleanup(@() rmdir(folder, 's'));
%! link = fullfile(folder, 'checkout');
%! assert(symlink(pwd, link), 0);
%! output = fullfile(link, 'matlab', 'pkg', 'must_not_exist');
%! fail('build_pkg(output, which("ricemath_astroobs_mex"))', 'outside the checkout');
%! assert(exist(output, 'dir'), 0);
