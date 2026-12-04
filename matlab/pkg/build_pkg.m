function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage and archive a local Octave package outside the checkout.
    % Usage: archive = build_pkg(out_dir, mex_file); paths are character vectors.
    % The MEX must be built for the installing Octave platform and version.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    while ~isfolder(ancestor)
        ancestor = fileparts(ancestor);
    end
    ancestor = canonicalize_file_name(ancestor);
    if strcmp(ancestor, root) || strncmp(ancestor, [root filesep], numel(root) + 1)
        error('ricemath:package:path', 'Output directory must be outside the checkout');
    end
    assert(isfile(mex_file), 'MEX file does not exist');
    mex_file = canonicalize_file_name(mex_file);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    crate_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(strcmp(version{1}, crate_version{1}), 'Package version differs from Cargo.toml');
    mkdir(out_dir);
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    name = ['ricemath-finitefieldscodes-' version{1}];
    package = fullfile(staging, name);
    mkdir(package);
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), ...
             fullfile(package, 'inst', '+ricemath'));
    copyfile(mex_file, fullfile(package, 'inst'));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    write_index(root, package);
    archive = fullfile(out_dir, [name '.tar.gz']);
    tar(archive, {name}, staging);
end

function write_index(root, package)
    % Obtain the public inventory from the binding generator, never a second list.
    previous = pwd();
    cleanup = onCleanup(@() cd(previous));
    cd(root);
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, 'Cannot list binding functions');
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write package INDEX');
    close_file = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-finitefieldscodes >> Finite fields and codes\n');
    fprintf(file, 'Exact integer functions\n');
    names = strsplit(strtrim(listing));
    for index = 1:numel(names)
        fprintf(file, ' ricemath.finitefieldscodes.%s\n', names{index});
    end
end
