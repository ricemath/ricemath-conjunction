function test_distance3()
    % TEST_DISTANCE3 The three-dimensional miss distance against the reference files.
    % Copyright (c) 2026 Kevin J. Rice
    check_reference('distance3.tsv', '', 2^-52, 2^-1022);
    check_reference('distance3_f32.tsv', '_f32', 2^-23, 2^-126);
    check_invalid();
end

function check_reference(file, suffix, eps_value, tiny)
    % Given the reference rows, When each is called, Then the result is inside the Rust bound.
    path = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data', file);
    lines = strsplit(fileread(path), "\n");
    seen = 0;
    for index = 1:numel(lines)
        line = lines{index};
        if isempty(line) || line(1) == '#'
            continue
        end
        row = strsplit(line, "\t");
        name = row{1};
        if ~any(strcmp(name, {'mahalanobis_3d', 'mahalanobis_3d_tail'}))
            continue
        end
        func = str2func(['ricemath.conjunction.' name]);
        for k = 2:numel(row)
            parts = strsplit(row{k}, '|');
            a = sscanf(parts{1}, '%f').';
            res = strsplit(strtrim(parts{2}), ' ');
            if strcmp(name, 'mahalanobis_3d_tail')
                args = {a(1)};
            else
                args = {a(1:3)', a(4:6)', a(7:12)', a(13:18)'};
            end
            if ~isempty(suffix)
                args = cellfun(@single, args, 'UniformOutput', false);
            end
            seen = seen + 1;
            if ~strcmp(res{1}, '-')
                try
                    func(args{:});
                    error('test:missing', 'Expected an error');
                catch fault
                    assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
                end
                continue
            end
            want = str2double(res{2});
            bound = 64 * eps_value * str2double(res{3}) * abs(want) + tiny;
            assert(abs(double(func(args{:})) - want) <= bound, [name suffix ' row']);
        end
    end
    assert(seen >= 50, 'too few reference rows');
end

function check_invalid()
    % Given d below 0, When the tail runs, Then the caller gets invalid_input.
    [result, err] = ricemath.conjunction.mahalanobis_3d_tail(-1);
    assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'));
    assert(abs(ricemath.conjunction.mahalanobis_3d_tail(2) - 0.261464129949111) < 1e-14);
end

%!test
%! test_distance3();
