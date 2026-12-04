function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a host-specific Octave package outside the source checkout.
    % out_dir receives the archive; mex_file must be built for the target Octave.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    % Resolve existing ancestors too, so symlinks cannot place staging in the tree.
    ancestor = out_dir;
    while ~isfolder(ancestor)
        ancestor = fileparts(ancestor);
    end
    resolved = canonicalize_file_name(ancestor);
    source = canonicalize_file_name(root);
    if strcmp(resolved, source) || strncmp(resolved, [source filesep()], numel(source) + 1)
        error('build_pkg:location', 'Output directory must be outside the checkout');
    end
    assert(isfile(mex_file), 'MEX file does not exist');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\s]+)', 'tokens', 'once');
    assert(~isempty(version), 'DESCRIPTION has no Version');
    mkdir(out_dir);
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-conjunction-' version{1}];
    package = fullfile(staging, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(package, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(package, 'inst', ['ricemath_conjunction_mex.' mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    % Octave requires COPYING in addition to the original licence filenames.
    write_text(fullfile(package, 'COPYING'), ...
               [fileread(fullfile(root, 'LICENSE-MIT')) newline() ...
                fileread(fullfile(root, 'LICENSE-APACHE'))]);
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, listed] = system(['python3 -I ' shell_quote(generator) ' --list']);
    assert(status == 0, 'Cannot list the generated API');
    names = [strsplit(strtrim(listed)), {'version'}];
    entries = cellfun(@(name) [' ricemath.conjunction.' name newline()], ...
                      names, 'UniformOutput', false);
    write_text(fullfile(package, 'INDEX'), ...
               ['ricemath-conjunction >> Conjunction geometry and probability' newline() ...
                'Conjunction' newline() entries{:}]);
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function write_text(filename, text)
    % WRITE_TEXT Close every staged text file even if writing fails.
    file = fopen(filename, 'w');
    assert(file >= 0, 'Cannot write package metadata');
    cleanup = onCleanup(@() fclose(file));
    assert(fprintf(file, '%s', text) == numel(text), 'Incomplete package metadata');
end

function quoted = shell_quote(text)
    % SHELL_QUOTE Preserve literal POSIX paths, including embedded apostrophes.
    quoted = ['''' strrep(text, '''', '''"''"''') ''''];
end
