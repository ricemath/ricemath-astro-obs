function [result, s] = ricemath_astroobs_settings_load(op, varargin)
    % ricemath_astroobs_settings_load  Settings from a file or the environment.
    % Inputs: op (file, env, process, describe) and its argument: a file name for file, a struct
    %   of variables for env, none for process, the settings for describe.
    % Outputs: result (the settings, or the table of keys for describe) and the settings.
    % Errors: ricemath:astroobs:<kind name> for refused text; an error for an unreadable file.
    % Order of the layers: defaults, file (RICEMATH_CONFIG), environment (RICEMATH_ASTROOBS_*),
    % program calls, the settings argument of a call. There is no search for a file.
    % Copyright (c) 2026 Kevin J. Rice
    switch op
        case 'file'
            [~, s] = ricemath_astroobs_settings('default', []);
            s = apply_file(s, varargin{1});
        case 'env'
            [~, s] = ricemath_astroobs_settings('default', []);
            s = apply_environ(s, varargin{1});
        case 'process'
            [~, s] = ricemath_astroobs_settings('default', []);
            named = getenv('RICEMATH_CONFIG');
            if ~isempty(named)
                s = apply_file(s, named);
            end
            s = apply_environ(s, environ());
        case 'describe'
            s = varargin{1};
            s = describe(s);
        otherwise
            error('ricemath:astroobs:argument', 'unknown operation %s', op);
    end
    result = s;
end

function s = apply_file(s, path)
    fid = fopen(path, 'r');
    if fid < 0
        error('ricemath:astroobs:file', 'cannot read %s', path);
    end
    text = fread(fid, Inf, 'uint8=>char')';
    fclose(fid);
    [~, name, ext] = fileparts(path);
    if strcmp([name ext], '.env') || strcmp(ext, '.env') || strncmp([name ext], '.env.', 5)
        op = 'apply_env_text';
    else
        op = 'apply_yaml';
    end
    [~, s] = ricemath_astroobs_settings(op, s, text, 'layer:file');
end

function s = apply_environ(s, variables)
    names = sort(fieldnames(variables));
    for k = 1:numel(names)
        if strncmp(names{k}, 'RICEMATH_ASTROOBS_', 18)
            [~, s] = ricemath_astroobs_settings('apply_env_var', s, names{k}, ...
                                                variables.(names{k}), 'layer:environment');
        end
    end
end

function variables = environ()
    variables = struct();
    command = 'env';
    if ispc()
        command = 'set';
    end
    [~, text] = system(command);
    for line = strsplit(text, "\n")
        tokens = regexp(line{1}, '^(RICEMATH_[A-Z0-9_]+)=(.*)$', 'tokens', 'once');
        if ~isempty(tokens)
            variables.(tokens{1}) = strtrim(tokens{2});
        end
    end
end

function table = describe(s)
    text = ricemath_astroobs_settings('yaml', s);
    table = struct();
    for line = strsplit(text, "\n")
        tokens = regexp(line{1}, '^\s+([A-Za-z0-9_.]+):\s*(.*?)\s*$', 'tokens', 'once');
        if ~isempty(tokens) && isempty(regexp(tokens{1}, '_sd$', 'once'))
            key = strrep(tokens{1}, '.', '__');
            layer = 'default';
            if isfield(s.source, key)
                layer = s.source.(key);
            end
            table.(key) = struct('value', tokens{2}, 'source', layer);
        end
    end
end
