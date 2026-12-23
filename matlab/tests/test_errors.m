function test_errors()
    % TEST_ERRORS Given C failures, both output forms retain status and details.
    % Copyright (c) 2026 Kevin J. Rice
    for precision = {'double', 'single'}
        zero = cast(0, precision{1});
        [result, err] = ricemath.conjunction.normal_centred(zero, zero - 1);
        assert(isempty(result));
        assert(err.status == 513 && err.code == err.status && err.set == 0);
        assert(strcmp(err.kind_name, 'invalid_input'));
        assert(strcmp(err.field, 'half'));
        assert(strcmp(err.reason, 'must be finite and at least 0'));
        assert(strcmp(err.message, 'invalid input half: must be finite and at least 0'));
        assert(~isfield(err, 'expected') && ~isfield(err, 'found_value'));
        try
            ricemath.conjunction.normal_centred(zero, zero - 1);
            error('test:missing', 'Expected an input error');
        catch fault
            assert(strcmp(fault.identifier, ['ricemath:conjunction:' err.kind_name]));
            assert(strcmp(fault.message, err.message));
        end
        encounter = cast([0; 0; 1; 0; 1], precision{1});
        [result, err] = ricemath.conjunction.pc_max_small_radius(encounter, zero + 1);
        assert(isempty(result) && err.status == 2 && isempty(err.field));
        assert(strcmp(err.message, 'no value: zero miss distance has no maximum'));
        [result, err] = ricemath.conjunction.normal_centred(zero, zero + 1);
        assert(~isempty(result) && isempty(err));
        [result, err] = ricemath.conjunction.normal_centred([zero, zero], [1, -1]);
        assert(isempty(result) && err.status == 513);
        [result, err] = ricemath.conjunction.normal_centred(zeros(0, 2, precision{1}), 1);
        assert(isempty(result) && isempty(err));
    end
    test_replay(true);
end

%!test
%! test_errors();

%!test
%! [value, err] = ricemath.conjunction.pc_monte_carlo( ...
%!     [0; 0; 0; 0; 1; 0], zeros(36, 1), 1, [], 0.05);
%! assert(isempty(value));
%! assert(strcmp(err.field, 'normals'));
%! assert(strcmp(err.kind_name, 'invalid_input'));
