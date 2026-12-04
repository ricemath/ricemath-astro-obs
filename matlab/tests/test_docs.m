function test_docs(document)
    % test_docs  Check the documented example, output, and complete API table.
    % Inputs: optional document text, used to check drift diagnostics.
    % Outputs: none. Errors: an assertion names the first differing output line.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    example = regexp(document, '## Example\s+```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(example), 'missing example code block');
    assert(strcmp(example{1}, script), 'documented MATLAB block differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    output = regexp(document, [marker '\s+```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(output), 'missing expected output block');
    actual = strsplit(evalc(script), '\n', 'collapsedelimiters', false);
    expected = strsplit(output{1}, '\n', 'collapsedelimiters', false);
    for k = 1:max(numel(actual), numel(expected))
        assert(k <= numel(actual) && k <= numel(expected), ...
               'example output line %d: line count differs', k);
        assert(strcmp(actual{k}, expected{k}), ...
               'example output line %d: expected "%s", got "%s"', ...
               k, expected{k}, actual{k});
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
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! start = strfind(document, marker) + numel(marker);
%! changed = [document(1:start) strrep(document(start + 1:end), 'airmass:', 'changed:')];
%! fail('test_docs(changed)', 'example output line 1');
