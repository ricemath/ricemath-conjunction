function test_uncertain()
    % TEST_UNCERTAIN Scenarios of tests/features/conjunction_matlab.feature, run through the MEX.
    % Copyright (c) 2026 Kevin J. Rice
    check_plain();
    check_reference();
    check_inputs();
    check_warnings();
    check_jump();
end

function item = measured(value, deviation)
    % MEASURED Build one scalar struct with value and std_dev.
    item = struct('value', value, 'std_dev', deviation);
end

function check_plain()
    % Given numbers and the previous API, When a function runs, Then it returns a plain array.
    e = [1; 0.5; 4; 0.5; 2];
    plain = ricemath.conjunction.pc_foster(e, 1.5);
    assert(isa(plain, 'double') && isscalar(plain) && ~isstruct(plain));
    plain32 = ricemath.conjunction.pc_foster(single(e), single(1.5));
    assert(isa(plain32, 'single'));
    try
        ricemath.conjunction.pc_foster(e);
        error('test:missing', 'Expected an argument error');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
    end
    try
        ricemath.conjunction.pc_foster(e, -1);
        error('test:missing', 'Expected an input error');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
    end
    out = ricemath.conjunction.pc_foster(e, measured(1.5, 0));
    assert(isequal(out.value, plain) && out.std_dev == 0);
    assert(isequal(out.gradient, out.gradient) && numel(out.gradient) == 6);
    out32 = ricemath.conjunction.pc_foster(single(e), measured(single(1.5), single(0.1)));
    assert(isa(out32.value, 'single') && isa(out32.gradient, 'single'));
end

function names = takes_encounter()
    % TAKES_ENCOUNTER Functions whose first argument is the packed encounter.
    names = {'pc_small_radius', 'pc_foster', 'pc_chan', 'pc_equal_area_square', ...
             'pc_max_small_radius', 'pc_orientation_bounds', 'pc_max_major_axis', ...
             'pc_max_orientation_scale', 'pc_small_radius_scaled', 'pc_dilution_scales'};
end

function check_reference()
    % Given the reference file, When each function runs with structs, Then the results agree.
    path = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data', ...
                    'uncertain_reference.tsv');
    lines = strsplit(fileread(path), "\n");
    seen = {};
    for index = 1:numel(lines)
        row = strsplit(lines{index}, "\t");
        if isempty(lines{index}) || lines{index}(1) == '#' || numel(row) < 7 || ...
           isempty(regexp(row{1}, '_u$', 'once')) || isempty(regexp(row{2}, '^independent', 'once'))
            continue
        end
        name = regexprep(row{1}, '_u$', '');
        field = '';
        parts = strsplit(row{2}, '/');
        if numel(parts) > 1
            field = parts{2};
        end
        v = sscanf(row{3}, '%f').';
        u = sscanf(row{4}, '%f').';
        want_gradient = sscanf(row{5}, '%f').';
        want_sd = sscanf(row{6}, '%f');
        want_value = sscanf(row{7}, '%f');
        items = arrayfun(@(k) measured(v(k), u(k)), 1:numel(v), 'UniformOutput', false);
        plain_items = num2cell(v);
        if any(strcmp(name, takes_encounter()))
            items = [{items(1:5)}, items(6:end)];
            plain_items = [{v(1:5).'}, plain_items(6:end)];
        end
        func = str2func(['ricemath.conjunction.' name]);
        lastwarn('');
        warning('off', 'ricemath:conjunction:near_limit');
        out = func(items{:});
        plain = func(plain_items{:});
        value = out.value;
        deviation = out.std_dev;
        gradient = out.gradient;
        if ~isempty(field)
            value = value.(field);
            deviation = deviation.(field);
            gradient = gradient.(field);
            plain = plain.(field);
        elseif isstruct(value)
            value = value.var_major;
            deviation = deviation.var_major;
            gradient = gradient.var_major;
            plain = plain.var_major;
        end
        assert(abs(value - want_value) <= 1e-9 * abs(want_value), row{1});
        assert(abs(deviation - want_sd) <= 1e-9 * abs(want_sd), row{1});
        assert(isequal(size(gradient), size(want_gradient)));
        for k = 1:numel(want_gradient)
            if want_gradient(k) == 0
                assert(gradient(k) == 0);
            else
                assert(abs(gradient(k) - want_gradient(k)) <= 1e-9 * abs(want_gradient(k)));
            end
        end
        assert(typecast(value, 'uint64') == typecast(plain, 'uint64'), 'nominal bits');
        seen{end + 1} = name; %#ok<AGROW>
    end
    warning('on', 'ricemath:conjunction:near_limit');
    assert(numel(unique(seen)) == 18, 'every in-scope function has a reference row');
end

function check_inputs()
    % Given bad input, When a call runs, Then the error names the problem.
    array = struct('value', {0.5, 0.5}, 'std_dev', {0.1, 0.1});
    try
        ricemath.conjunction.normal_quantile(array);
        error('test:missing', 'Expected an error');
    catch fault
        assert(~isempty(strfind(fault.message, 'Struct arrays')));
    end
    for bad = [-1, Inf, NaN]
        [result, err] = ricemath.conjunction.normal_quantile(measured(0.5, bad));
        assert(isempty(result) && strcmp(err.field, 'std_dev') && err.status == 513);
        try
            ricemath.conjunction.normal_quantile(measured(0.5, bad));
            error('test:missing', 'Expected an error');
        catch fault
            assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
            assert(~isempty(strfind(fault.message, 'std_dev')));
        end
    end
    [result, err] = ricemath.conjunction.normal_quantile(measured(1.5, 0.1));
    [plain_result, plain_err] = ricemath.conjunction.normal_quantile(1.5);
    assert(isempty(result) && err.status == plain_err.status && strcmp(err.field, 'p'));
    assert(strcmp(err.reason, plain_err.reason));
    [result, err] = ricemath.conjunction.normal_quantile(measured(0.5, 0.1));
    assert(~isempty(result) && isempty(err));
    for bad = {struct('value', 1), 'text', {1}, struct('value', [1 2], 'std_dev', 0)}
        try
            ricemath.conjunction.normal_quantile(bad{1});
            error('test:missing', 'Expected an error');
        catch fault
            assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
        end
    end
    zero_miss = {measured(0, 0), 0, 1, 0, 1};
    [result, err] = ricemath.conjunction.pc_max_small_radius(zero_miss, measured(1, 0.1));
    assert(isempty(result) && err.status == 2, 'core no_value reason is kept');
    packed = struct('value', [1; 0.5; 4; 0.5; 2], 'std_dev', [0.1; 0; 0; 0; 0]);
    cells = {measured(1, 0.1), 0.5, 4, 0.5, 2};
    first = ricemath.conjunction.pc_foster(packed, 1.5);
    second = ricemath.conjunction.pc_foster(cells, 1.5);
    assert(isequal(first.value, second.value) && isequal(first.gradient, second.gradient));
end

function check_warnings()
    % Given an interval that crosses a limit, When a call runs, Then near_limit names the input.
    lastwarn('');
    out = ricemath.conjunction.normal_quantile(measured(0.001, 0.0006));
    [message, id] = lastwarn();
    assert(strcmp(id, 'ricemath:conjunction:near_limit'));
    assert(~isempty(regexp(message, 'input p$', 'once')));
    assert(isfinite(out.value) && isfinite(out.std_dev) && numel(out.gradient) == 1);
    lastwarn('');
    out = ricemath.conjunction.normal_quantile(measured(0.5, 0.001));
    assert(isempty(lastwarn()) && out.std_dev > 0);
    lastwarn('');
    out = ricemath.conjunction.normal_centred(measured(8, 0.001), measured(0.125, 0.001));
    assert(out.std_dev >= 0 && numel(out.gradient) == 2);
    assert(strcmp(lastwarn(), '') || ~isempty(strfind(lastwarn(), 'near_limit')));
end

function check_jump()
    % Given a jump, When an output is unavailable, Then it is NaN with a reason and others stay.
    warning('off', 'ricemath:conjunction:near_limit');
    out = ricemath.conjunction.principal_2d(measured(1.001, 0.01), 0, 1);
    assert(isnan(out.value.angle) && isnan(out.std_dev.angle) && all(isnan(out.gradient.angle)));
    assert(~isempty(strfind(out.unavailable.angle, 'unavailable')));
    assert(isfinite(out.value.var_major) && isfinite(out.std_dev.var_major));
    assert(~isfield(out.unavailable, 'var_major'));
    out = ricemath.conjunction.principal_2d(measured(1, 0.01), 0, 1);
    assert(isnan(out.value.var_major) && isfield(out.unavailable, 'var_major'));
    warning('on', 'ricemath:conjunction:near_limit');
end

%!test
%! test_uncertain();
