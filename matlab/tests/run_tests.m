function failures = run_tests()
    % RUN_TESTS Run every MATLAB/Octave binding test and return the failure count.
    % Usage: failures = run_tests(); output counts failed or missing test blocks.
    % Copyright (c) 2026 Kevin J. Rice

    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        file = fullfile(files(index).folder, files(index).name);
        [passed, total] = test(file, 'quiet');
        if passed < total
            fprintf('FAILED: %s passed %d of %d tests\n', file, passed, total);
            test(file, 'verbose');
        end
        failures = failures + total - passed + (total == 0);
    end
end
