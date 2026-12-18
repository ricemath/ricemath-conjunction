function test_pkg(work)
    % TEST_PKG Given a binary archive, install and call it outside the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        work = tempname();
        % Given a checkout-local TMPDIR, stage outside the checkout; build_pkg rejects it.
        if strncmp(work, [root filesep()], numel(root) + 1)
            work = tempname('/tmp');
        end
        mkdir(work);
        cleanup = onCleanup(@() rmdir(work, 's'));
        command = sprintf('addpath(''%s''); test_pkg(''%s'');', ...
                          fullfile(root, 'matlab', 'tests'), work);
        % Given a child error, the package test must not report a false pass.
        expect_failure(@() run_octave('error(''test_pkg:expected'', ''Expected failure'');'), ...
                       'test_pkg:child');
        run_octave(command);
        return
    end
    % A child interpreter isolates pkg registries without restoring home files.
    [py_status, ~] = system('python3 --version');
    if py_status ~= 0
        disp('SKIP test_pkg: python3 is missing');
        return
    end
    addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fullfile(root, 'target', 'matlab'));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_conjunction_mex');
    % Given a checkout output path, reject it before creating any files.
    expect_failure(@() build_pkg(fullfile(root, 'matlab', 'pkg', 'staging'), mex_file), ...
                   'build_pkg:location');
    [status, message] = symlink(root, fullfile(work, 'checkout-link'));
    assert(status == 0, message);
    expect_failure(@() build_pkg(fullfile(work, 'checkout-link', 'staging'), mex_file), ...
                   'build_pkg:location');
    unlink(fullfile(work, 'checkout-link'));
    archive = build_pkg(fullfile(work, 'archive'), mex_file);
    assert(isfile(archive));
    unpacked = fullfile(work, 'unpacked');
    untar(archive, unpacked);
    folders = dir(fullfile(unpacked, 'ricemath-conjunction-*'));
    staged = fullfile(folders(1).folder, folders(1).name);
    description = fileread(fullfile(staged, 'DESCRIPTION'));
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(~isempty(strfind(description, ['Version: ' version{1}])));
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(strcmp(fileread(fullfile(staged, license{1})), ...
                      fileread(fullfile(root, license{1}))));
    end
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0);
    names = strsplit(strtrim(listed));
    index_text = fileread(fullfile(staged, 'INDEX'));
    for index = 1:numel(names)
        assert(~isempty(strfind(index_text, ['ricemath.conjunction.' names{index}])));
    end
    pkg('local_list', fullfile(work, 'local-list'));
    pkg('global_list', fullfile(work, 'global-list'));
    pkg('prefix', fullfile(work, 'prefix'), fullfile(work, 'arch'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(mex_file));
    clear ricemath_conjunction_mex;
    pkg('load', 'ricemath-conjunction');
    callable = which('ricemath.conjunction.normal_centred');
    assert(strncmp(callable, work, numel(work)), 'Call must use the installed package');
    assert(strncmp(which('ricemath_conjunction_mex'), work, numel(work)));
    assert(abs(ricemath.conjunction.normal_centred(0, 1) - erf(1 / sqrt(2))) < 1e-15);
    assert(isa(ricemath.conjunction.normal_centred(single(0), 1), 'single'));
    pkg('unload', 'ricemath-conjunction');
    pkg('uninstall', '-local', 'ricemath-conjunction');
    assert(isempty(pkg('list', 'ricemath-conjunction')));
end

function expect_failure(action, identifier)
    % EXPECT_FAILURE Ensure forbidden staging is rejected with the specific error.
    try
        action();
        error('test:missing', 'Expected staging rejection');
    catch fault
        assert(strcmp(fault.identifier, identifier));
    end
end

function run_octave(command)
    % RUN_OCTAVE Return child failures to the test runner.
    [status, output] = system(['octave --no-gui --norc --quiet --eval ' ...
                               shell_quote(command) ' 2>&1']);
    if status ~= 0
        error('test_pkg:child', 'Octave child failed (status %d): %s', status, output);
    end
end

function quoted = shell_quote(text)
    % SHELL_QUOTE Preserve literal POSIX command text in the child process.
    quoted = ['''' strrep(text, '''', '''"''"''') ''''];
end

%!test
%! test_pkg();
