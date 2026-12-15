function test_docs(document)
    % test_docs  Run every documented example, compare its output, and check the API table.
    % Inputs: optional document text, used to check drift diagnostics.
    % Outputs: none. Errors: an assertion names the first differing output line.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    pairs = regexp(document, '```matlab\n([^`]*)```\s*```text\n([^`]*)```', 'tokens');
    assert(~isempty(pairs), 'missing example code block');
    assert(strcmp(pairs{1}{1}, script), 'documented MATLAB block differs from example.m');
    assert(numel(pairs) > 50, 'a function section has no checked example');
    for p = 1:numel(pairs)
        check_pair(pairs{p}{1}, pairs{p}{2});
    end
    command = sprintf('python3 -I "%s" --list', ...
                      fullfile(root, 'tools', 'matlab', 'gen_mex.py'));
    [status, listing] = system(command);
    assert(status, 0);
    for name = strsplit(strtrim(listing), '\n')
        assert(~isempty(strfind(document, ['`ricemath.astroobs.' name{1} '('])), ...
               'API table missing %s', name{1});
    end
end

%!test
%! % Given the document, when its example runs, then code, output, and API coverage agree.
%! test_docs();

%!test
%! % Given changed output, when checked, then the diagnostic identifies its line.
%! document = fileread(fullfile(pwd, 'docs', 'matlab.md'));
%! start = strfind(document, '```text') + 7;
%! changed = [document(1:start(1)) strrep(document(start(1) + 1:end), 'airmass:', 'changed:')];
%! fail('test_docs(changed)', 'example output line 1');

function check_pair(script, expected_text)
    % check_pair  Run one documented block and compare its output with the next block.
    % Inputs: block code and expected output text. Outputs: none.
    % Errors: an assertion names the first differing output line.
    % Copyright (c) 2026 Kevin J. Rice
    actual = strsplit(evalc(script), '\n', 'collapsedelimiters', false);
    expected = strsplit(expected_text, '\n', 'collapsedelimiters', false);
    for k = 1:max(numel(actual), numel(expected))
        assert(k <= numel(actual) && k <= numel(expected), ...
               'example output line %d: line count differs', k);
        assert(strcmp(actual{k}, expected{k}), ...
               'example output line %d: expected "%s", got "%s"', ...
               k, expected{k}, actual{k});
    end
end
