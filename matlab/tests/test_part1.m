function test_part1()
    % TEST_PART1 Check gateway dispatch, native bits, shapes, and failures.
    % Copyright (c) 2026 Kevin J. Rice
    names = ricemath_conjunction_mex('functions');
    [ready, listed] = generator_names();
    if ready
        assert(isequal(sort(names(:)), sort(strsplit(listed)')));
    end
    for index = 1:numel(names)
        assert(~isempty(which(['ricemath.conjunction.' names{index}])));
    end
    manifest = fileread('Cargo.toml');
    version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(ricemath.conjunction.version(), version{1}));
    result = ricemath.conjunction.apsis_gap([2; 3], 0, [4, 5, 6], 0);
    assert(isequal(size(result), [2, 3]));
    assert(isequal(result, [2, 3, 4; 1, 2, 3]));
    assert(isempty(ricemath.conjunction.normal_centred(zeros(0, 2), 1)));
    try
        ricemath.conjunction.normal_centred(0, -1);
        error('test:missing', 'Expected an input error');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
    end
    % Expected bits come from one native Rust fixture_results run in the gate.
    lines = strsplit(strtrim(fileread(getenv('RICEMATH_CONJUNCTION_RESULTS'))), '\n');
    wanted = {'principal_2d', 'normal_centred', 'apsis_gap'};
    ids = [6, 10, 15];
    for precision = {'f64', 'f32'}
        for index = 1:numel(wanted)
            prefix = sprintf('R\t%s\t%d\t', precision{1}, ids(index));
            row = lines{find(strncmp(lines, prefix, numel(prefix)), 1)};
            cells = strsplit(row, '\t', 'collapsedelimiters', false);
            assert(strcmp(cells{7}, '0'));
            args = num2cell(from_bits(cells{5}));
            expected = from_bits(cells{6});
            if strcmp(precision{1}, 'f32')
                args = cellfun(@single, args, 'UniformOutput', false);
                expected = single(expected);
            end
            actual = feval(['ricemath.conjunction.' wanted{index}], args{:});
            if isstruct(actual)
                actual = cell2mat(struct2cell(actual))';
            end
            assert(isequal(typecast(actual(:), 'uint8'), typecast(expected(:), 'uint8')));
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

function values = from_bits(text)
    % FROM_BITS Decode native hexadecimal double words without rounding.
    % Copyright (c) 2026 Kevin J. Rice
    words = char(strsplit(text));
    bits = bitor(bitshift(uint64(hex2dec(words(:, 1:8))), 32), ...
                 uint64(hex2dec(words(:, 9:16))));
    values = typecast(bits, 'double')';
end

%!test
%! test_part1();
