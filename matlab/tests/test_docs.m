function test_docs()
    % TEST_DOCS Given the guide, its script, output and API match the binding.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n(% EXAMPLE[\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(block), 'Missing example script block');
    assert(strcmp(block{1}, script), 'Document MATLAB block differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing expected output block');
    output = evalc(script);
    compare_lines(block{1}, output);
    % Given a changed output line, comparison fails with its line number.
    changed = ['changed' block{1}(find(block{1} == newline(), 1):end)];
    try
        compare_lines(changed, output);
        error('test:missing', 'Expected changed document output to fail');
    catch fault
        assert(strcmp(fault.identifier, 'test_docs:output'));
        assert(~isempty(strfind(fault.message, 'line 1')));
    end
    [ready, listed] = generator_names();
    if ready
        names = [strsplit(listed), {'version'}];
        for index = 1:numel(names)
            assert(~isempty(strfind(document, ['`ricemath.conjunction.' names{index} '('])), ...
                   ['Missing API call: ' names{index}]);
        end
    end
end

function [ready, listed] = generator_names()
    % GENERATOR_NAMES Return the API names. Skip with a reason when Python is missing.
    [status, ~] = system('python3 --version');
    if status ~= 0
        disp('SKIP generator list: python3 is missing');
        ready = false;
        listed = '';
        return
    end
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    ready = true;
    listed = strtrim(listed);
end

function compare_lines(expected, actual)
    % COMPARE_LINES Report the first differing output line, including missing lines.
    wanted = strsplit(expected, '\n', 'collapsedelimiters', false);
    found = strsplit(actual, '\n', 'collapsedelimiters', false);
    for index = 1:max(numel(wanted), numel(found))
        if index > numel(wanted) || index > numel(found) || ...
           ~strcmp(wanted{index}, found{index})
            error('test_docs:output', 'Example output differs at line %d', index);
        end
    end
end

%!test
%! test_docs();
