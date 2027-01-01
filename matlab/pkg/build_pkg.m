function archive = build_pkg(out_dir, mex_file)
    % build_pkg  Stage a binary Octave package outside the checkout.
    % Inputs: output directory and the prebuilt ricemath_astroobs_mex MEX file.
    % Outputs: absolute path of ricemath-astroobs-<version>.tar.gz.
    % Errors: invalid paths, generator failure, or filesystem errors.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = resolved_path(out_dir);
    assert(~strcmp(out_dir, root) && ...
           ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'output directory must be outside the checkout');
    assert(exist(mex_file, 'file') ~= 0, 'MEX file does not exist');
    description = fullfile(root, 'matlab', 'pkg', 'DESCRIPTION');
    version = regexp(fileread(description), 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = regexp(fileread(fullfile(root, 'Cargo.toml')), ...
                      'version\s*=\s*"([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, manifest{1}), 'package version differs from Cargo.toml');
    [status, listing] = system(sprintf('python3 -I "%s" --list', ...
                                       fullfile(root, 'tools', 'matlab', 'gen_mex.py')));
    assert(status == 0, 'cannot list generated functions');
    mkdir(out_dir);
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-astroobs-' version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab', 'src', '*'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copyfile(mex_file, fullfile(inst, ['ricemath_astroobs_mex.' mexext()]));
    settings_mex = ['ricemath_astroobs_settings_mex.' mexext()];
    copyfile(fullfile(fileparts(mex_file), settings_mex), fullfile(inst, settings_mex));
    copyfile(description, fullfile(package, 'DESCRIPTION'));
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    index = fopen(fullfile(package, 'INDEX'), 'w');
    assert(index >= 0, 'cannot write INDEX');
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-astroobs >> Observational astronomy\nAstronomy\n');
    for entry = strsplit(strtrim(listing), '\n')
        fprintf(index, '  ricemath.astroobs.%s\n', entry{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, stage);
end

function resolved = resolved_path(folder)
    % resolved_path  Resolve symlinks before creating any output directory.
    folder = make_absolute_filename(folder);
    resolved = canonicalize_file_name(folder);
    if isempty(resolved)
        [parent, name, extension] = fileparts(folder);
        assert(~strcmp(parent, folder), 'cannot resolve output directory');
        resolved = fullfile(resolved_path(parent), [name extension]);
    end
end
