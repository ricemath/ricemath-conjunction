function test_replay(errors_only)
    % TEST_REPLAY Given native fixture records, wrappers retain codes, fields and bits.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        errors_only = false;
    end
    path = getenv('RICEMATH_CONJUNCTION_RESULTS');
    assert(~isempty(path), 'RICEMATH_CONJUNCTION_RESULTS must name the native results file');
    lines = strsplit(strtrim(fileread(path)), '\n');
    names = ricemath_conjunction_mex('functions');
    % The native fixture list has no three-dimensional distance functions.
    % The reference files test those.
    names = names(cellfun(@isempty, strfind(names, 'mahalanobis_3d')));
    seen = false(2, numel(names));
    kinds = false(2, 256);
    count = 0;
    skipped = 0;
    checked = 0;
    differences = 0;
    ending = [];
    cases = {};
    for line = 1:numel(lines)
        text = lines{line};
        if strncmp(text, 'END ', 4)
            assert(isempty(ending) && ~isempty(regexp(text, '^END [0-9]+$', 'once')));
            ending = str2double(text(5:end));
            continue
        end
        assert(isempty(ending), 'Record after END');
        cells = strsplit(text, '\t', 'collapsedelimiters', false);
        assert(numel(cells) == 8 && strcmp(cells{1}, 'R'), 'Malformed record');
        precision = find(strcmp(cells{2}, {'f64', 'f32'}));
        number = str2double(cells{3}) + 1;
        status = str2double(cells{7});
        % Functions that this package does not offer yet (3D miss distance) are not replayed.
        if number > numel(names)
            skipped = skipped + 1;
            continue
        end
        assert(~isempty(precision) && number >= 1);
        assert(number == fix(number) && status >= 0 && status == fix(status));
        kind = mod(status, 256) + 1;
        seen(precision, number) = true;
        count = count + 1;
        cases{end + 1} = [cells{2} ':' cells{4}];
        if errors_only && (status == 0 || kinds(precision, kind))
            continue
        end
        kinds(precision, kind) = true;
        checked = checked + 1;
        try
            check_record(names{number}, number - 1, cells);
        catch fault
            differences = differences + 1;
            if differences <= 10
                fprintf('line %d, %s (%s): %s\n', line, names{number}, cells{4}, fault.message);
            end
        end
    end
    assert(isequal(count + skipped, ending), 'END count differs from replay count');
    assert(numel(unique(cases)) == count, 'Duplicate fixture case');
    assert(all(seen(:)), 'A bound function or precision has no fixture line');
    fprintf('MATLAB replay: %d lines, %d checked, %d differences\n', count, checked, differences);
    assert(differences == 0, 'Native fixture replay differs');
end

function check_record(name, number, cells)
    % CHECK_RECORD Compare both public error forms and every flattened result bit.
    args = from_bits(cells{5});
    if strcmp(cells{2}, 'f32')
        args = single(args);
    end
    packed = pack_args(number, args);
    callable = ['ricemath.conjunction.' name];
    [result, err] = feval(callable, packed{:});
    status = str2double(cells{7});
    field = cells{8};
    if strcmp(field, '-')
        field = '';
    end
    if status == 0
        assert(isempty(err) && isempty(field));
        assert(strcmp(result_bits(result), cells{6}), 'Result bits differ');
        return
    end
    assert(isempty(result) && isempty(cells{6}));
    assert(err.status == status && err.code == status && err.set == 0);
    assert(strcmp(err.field, field));
    kinds = {'invalid_input', 'no_value', 'no_convergence'};
    assert(strcmp(err.kind_name, kinds{mod(status, 256)}));
    assert(~isempty(err.reason));
    assert(isequal(sort(fieldnames(err)), ...
                   sort({'status'; 'kind_name'; 'message'; 'code'; 'set'; 'field'; 'reason'})));
    try
        feval(callable, packed{:});
        error('test:missing', 'One-output call did not throw');
    catch fault
        assert(strcmp(fault.identifier, ['ricemath:conjunction:' err.kind_name]));
        assert(strcmp(fault.message, err.message));
    end
end

function packed = pack_args(number, args)
    % PACK_ARGS Independently group native flat arguments into the public C layouts.
    switch number
        case {0, 1, 3, 4, 28, 29}
            counts = [6, 6];
        case 2
            counts = 6;
        case {5, 27}
            counts = [6, 6, 6, 6];
        case 30
            packed = {args(1:6)', args(7:42)', args(43), args(45:end)', args(44)};
            return
        case 7
            counts = 5;
        case {8, 11, 12, 13, 14, 17, 18, 19}
            counts = [5, 1];
        case {20, 21}
            counts = [5, 1, 1];
        case {25, 26}
            counts = [3, 3, 3];
        otherwise
            counts = ones(1, numel(args));
    end
    packed = cell(1, numel(counts));
    offset = 0;
    for index = 1:numel(counts)
        packed{index} = args(offset + (1:counts(index)))';
        offset = offset + counts(index);
    end
    assert(offset == numel(args));
end

function values = from_bits(text)
    % FROM_BITS Decode 64-bit words exactly; the field sentinel is never a number.
    if isempty(text)
        values = [];
        return
    end
    assert(~isempty(regexp(text, '^[0-9a-f]{16}( [0-9a-f]{16})*$', 'once')));
    values = hex2num(char(strsplit(text)))';
end

function text = result_bits(result)
    % RESULT_BITS Flatten C fields in declaration order and compare NaNs by bits too.
    if isstruct(result)
        fields = struct2cell(result);
        values = cellfun(@(value) double(value(:)), fields, 'UniformOutput', false);
        result = vertcat(values{:});
    end
    text = strjoin(cellstr(num2hex(double(result(:)))), ' ');
end

%!test
%! test_replay();

%!test
%! previous = getenv('RICEMATH_CONJUNCTION_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_CONJUNCTION_RESULTS', previous));
%! setenv('RICEMATH_CONJUNCTION_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected the missing variable error');
%! catch fault
%!     assert(~isempty(strfind(fault.message, 'RICEMATH_CONJUNCTION_RESULTS')));
%! end
