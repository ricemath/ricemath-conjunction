function failures = run_tests()
    % RUN_TESTS Run every Octave binding test and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    failures = 0;
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    for index = 1:numel(files)
        item = files(index);
        [passed, total] = test(fullfile(item.folder, item.name), 'quiet');
        failures = failures + max(1, total) - passed;
        fprintf('%s: %d/%d passed\n', item.name, passed, total);
    end
end
