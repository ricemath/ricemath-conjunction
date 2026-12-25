function test_uncertain_geometry()
    % TEST_UNCERTAIN_GEOMETRY Measured forms of the 11 geometry functions against the reference file.
    % Copyright (c) 2026 Kevin J. Rice
    check_reference();
    check_inputs();
    check_coverage();
end

function counts = packed_counts(name)
    % PACKED_COUNTS Number of values in each argument of the plain call.
    table = struct('closest_approach', [6 6], 'rtn_frame', 6, 'cov_rtn_to_inertial', [6 6], ...
        'cov_inertial_to_rtn', [6 6], 'encounter_plane_rtn', [6 6 6 6], ...
        'encounter_plane', [6 6 6 6], 'relative_state_rtn', [6 6], 'miss_vector_rtn', [6 6], ...
        'mahalanobis_2d', 5, 'ellipsoid_entry_exit', [3 3 3], 'ellipsoid_duration', [3 3 3], ...
        'encounter_frame', [6 6]);
    counts = table.(name);
end

function check_close(got, want, tol, label)
    % CHECK_CLOSE Compare vectors with a tolerance relative to the largest entry.
    top = max(abs(want));
    assert(numel(got) == numel(want), label);
    assert(all(abs(got(:) - want(:)) <= tol * top + 1e-300), label);
end

function check_reference()
    % Given the reference file, When each geometry function runs with measured inputs, Then it agrees.
    path = fullfile(fileparts(mfilename('fullpath')), '..', '..', 'tests', 'data', ...
                    'uncertain_geometry.tsv');
    lines = strsplit(fileread(path), "\n");
    seen = {};
    for index = 1:numel(lines)
        row = strsplit(lines{index}, "\t");
        if isempty(lines{index}) || lines{index}(1) == '#' || numel(row) < 8 || ...
           str2double(row{2}) ~= 0
            continue
        end
        name = row{1};
        v = sscanf(row{3}, '%f').';
        u = sscanf(row{4}, '%f').';
        want_value = sscanf(row{5}, '%f');
        want_jacobian = sscanf(row{6}, '%f');
        want_sd = sscanf(row{8}, '%f');
        counts = packed_counts(name);
        items = cell(1, numel(counts));
        at = 0;
        for k = 1:numel(counts)
            span = at + (1:counts(k));
            items{k} = struct('value', v(span), 'std_dev', u(span));
            at = at + counts(k);
        end
        func = str2func(['ricemath.conjunction.' name]);
        warning('off', 'ricemath:conjunction:near_limit');
        out = func(items{:});
        warning('on', 'ricemath:conjunction:near_limit');
        [value, deviation, gradient] = flatten(out);
        n = numel(v);
        check_close(value, want_value, 1e-12, [name ' value']);
        check_close(deviation, want_sd, 1e-6, [name ' std_dev']);
        jacobian = reshape(want_jacobian, n, []).';
        check_close(gradient, jacobian(:), 1e-6, [name ' gradient']);
        seen{end + 1} = name; %#ok<AGROW>
    end
    assert(numel(unique(seen)) >= 11, 'every geometry function has a reference row');
end

function [value, deviation, gradient] = flatten(out)
    % FLATTEN Return outputs in the order of the C layout, gradient rows one per output.
    if isstruct(out.value)
        value = cell2mat(struct2cell(out.value));
        deviation = cell2mat(struct2cell(out.std_dev));
        rows = struct2cell(out.gradient);
        gradient = cell2mat(cellfun(@(r) r(:).', rows, 'UniformOutput', false));
        gradient = gradient.';
    else
        value = out.value(:);
        deviation = out.std_dev(:);
        gradient = out.gradient(:);
    end
end

function check_inputs()
    % Given an invalid input, When a geometry function is called, Then the caller gets the folder error.
    state = struct('value', [7000 0 0 0 7.5 0], 'std_dev', 0.001 * ones(1, 6));
    bad = struct('value', [7000 0 0 0 7.5 0], 'std_dev', [-1 0 0 0 0 0]);
    [result, err] = ricemath.conjunction.rtn_frame(bad);
    assert(isempty(result) && strcmp(err.kind_name, 'invalid_input'));
    try
        ricemath.conjunction.rtn_frame(bad);
        error('test:missing', 'Expected an error');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
    end
    try
        ricemath.conjunction.closest_approach(state, struct('value', 1, 'std_dev', 0));
        error('test:missing', 'Expected an error');
    catch fault
        assert(strcmp(fault.identifier, 'ricemath:conjunction:invalid_input'));
    end
end

function check_coverage()
    % Given the C uncertain header, When the package is read, Then each propagation has a MATLAB function.
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_conjunction_uncertain.h'));
    names = regexp(header, 'int32_t rm_conjunction_(\w+)_propagate\(', 'tokens');
    missing = {};
    for k = 1:numel(names)
        file = fullfile(root, 'matlab', 'generated', '+ricemath', '+conjunction', ...
                        [names{k}{1} '.m']);
        if ~exist(file, 'file') || isempty(strfind(fileread(file), 'Measured:'))
            missing{end + 1} = names{k}{1}; %#ok<AGROW>
        end
    end
    assert(isempty(missing), ['no measured form: ' strjoin(missing, ' ')]);
end

%!test
%! test_uncertain_geometry();
