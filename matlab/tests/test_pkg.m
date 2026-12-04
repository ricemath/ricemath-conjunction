function test_pkg()
    % TEST_PKG Given a binary archive, install and call it outside the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    previous_path = path();
    [prefix, arch] = pkg('prefix');
    local_list = pkg('local_list');
    global_list = pkg('global_list');
    work = tempname();
    mkdir(work);
    restore = onCleanup(@() restore_package(work, previous_path, prefix, arch, ...
                                            local_list, global_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_conjunction_mex');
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

function restore_package(work, previous_path, prefix, arch, local_list, global_list)
    % RESTORE_PACKAGE Restore registries and search paths even after a failed test.
    clear ricemath_conjunction_mex;
    pkg('local_list', local_list);
    pkg('global_list', global_list);
    pkg('prefix', prefix, arch);
    path(previous_path);
    if isfolder(work)
        rmdir(work, 's');
    end
end

%!test
%! test_pkg();
