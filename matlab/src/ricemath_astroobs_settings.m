function [result, s] = ricemath_astroobs_settings(op, s, varargin)
    % ricemath_astroobs_settings  The settings record of the C library.
    % Inputs: op (default, get, set, set_named, apply_yaml, apply_env_text, apply_env_var,
    %   yaml, fingerprint, validate, with, with_u, with_propagate, align, key_count, info, copy),
    %   the settings s and the arguments of the op.
    %   The op default takes s = [].
    % Outputs: result (value, count, text or number), and the settings (changed by set ops).
    % Errors: ricemath:astroobs:<kind name> with the key and the line of a refused text.
    % The settings are a value: a call that changes them returns the new settings.
    % The C library parses the text; use ricemath_astroobs_settings_load for files.
    % Copyright (c) 2026 Kevin J. Rice
    if any(strcmp(op, {'align', 'key_count', 'info'}))
        [result, ~, err] = ricemath_astroobs_settings_mex(op, [], varargin{:});
        check_error(err);
        return
    end
    if strcmp(op, 'default')
        [result, block, err] = ricemath_astroobs_settings_mex('default', []);
        check_error(err);
        s = struct('block', block, 'source', struct());
        return
    end
    switch op
        case {'get', 'get_named', 'yaml', 'fingerprint', 'validate'}
            [result, ~, err] = ricemath_astroobs_settings_mex(op, s.block, varargin{:});
            check_error(err);
        case {'with', 'with_u', 'with_propagate'}
            [result, ~, err] = ricemath_astroobs_settings_mex(op, s.block, varargin{:});
            check_error(err);
        case 'copy'
            [result, s] = ricemath_astroobs_settings('default', []);
            [~, s] = ricemath_astroobs_settings('apply_yaml', s, ...
                                                ricemath_astroobs_settings('yaml', result));
            result = s;
        otherwise
            [result, s] = change(op, s, varargin{:});
    end
end

function [result, s] = change(op, s, varargin)
    % Run an op that changes the block, then mark the keys that changed with their layer.
    layer = 'program';
    if numel(varargin) > 0 && strncmp(varargin{end}, 'layer:', 6)
        layer = varargin{end}(7:end);
        varargin(end) = [];
    end
    before = ricemath_astroobs_settings('yaml', s);
    [result, block, err] = ricemath_astroobs_settings_mex(op, s.block, varargin{:});
    check_error(err);
    s.block = block;
    after = ricemath_astroobs_settings('yaml', s);
    s.source = mark(s.source, before, after, layer);
end

function source = mark(source, before, after, layer)
    was = lines_of(before);
    now = lines_of(after);
    keys = fieldnames(now);
    for k = 1:numel(keys)
        key = keys{k};
        if ~isfield(was, key) || ~strcmp(was.(key), now.(key))
            source.(regexprep(key, '_sd$', '')) = layer;
        end
    end
end

function table = lines_of(text)
    table = struct();
    for line = strsplit(text, "\n")
        tokens = regexp(line{1}, '^\s+([A-Za-z0-9_.]+):\s*(.*?)\s*$', 'tokens', 'once');
        if ~isempty(tokens)
            table.(strrep(tokens{1}, '.', '__')) = tokens{2};
        end
    end
end

function check_error(err)
    if isempty(err)
        return
    end
    text = sprintf('%s: %s', err.field, err.reason);
    if err.line > 0
        text = sprintf('%s (line %d)', text, err.line);
    end
    error(['ricemath:astroobs:' err.kind_name], '%s', text);
end
