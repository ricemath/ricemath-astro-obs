function failures = run_tests()
    % run_tests  Run test() on every matlab/tests/test_*.m file and return the failure count.
    %
    %   failures = run_tests()
    %
    % Inputs: none. Outputs: failures, the number of failed %!test blocks plus unreadable files.
    % Errors: none; a failing file is counted.
    %
    % Copyright (c) 2026 Kevin J. Rice

    here = fileparts(mfilename('fullpath'));
    files = dir(fullfile(here, 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(fullfile(here, files(k).name), 'quiet');
        failures = failures + (total - passed);
        printf('%s: %d of %d passed\n', files(k).name, passed, total);
    end
end
