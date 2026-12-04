function test_pkg()
    % test_pkg  Build and install only in a temporary package prefix.
    % Inputs/outputs: none. Errors: assertions or package manager failures.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    previous_path = path();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    global_list = pkg('global_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, previous_path, ...
                                           prefix, archprefix, list, global_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_astroobs_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('global_list', fullfile(folder, 'global_packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_astroobs_mex ricemath_astroobs_call;
    pkg('load', 'ricemath-astroobs');
    assert(strncmp(which('ricemath_astroobs_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath_astroobs_call'), folder, numel(folder)));
    assert(strncmp(which('ricemath.astroobs.airmass_plane_parallel'), folder, numel(folder)));
    assert(ricemath.astroobs.airmass_plane_parallel(0), 1);
    assert(ricemath.astroobs.airmass_plane_parallel(single(0)), single(1));
    pkg('unload', 'ricemath-astroobs');
    pkg('uninstall', '-local', 'ricemath-astroobs');
    assert(isempty(pkg('list', 'ricemath-astroobs')));
    clear cleanup;
    assert(exist(folder, 'dir'), 0);
end

function restore_package(folder, previous_path, prefix, archprefix, list, global_list)
    % restore_package  Restore interpreter state and remove only this test's temporary tree.
    clear ricemath_astroobs_mex ricemath_astroobs_call;
    path(previous_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    pkg('global_list', global_list);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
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
