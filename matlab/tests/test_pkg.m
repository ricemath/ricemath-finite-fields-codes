function test_pkg()
    % TEST_PKG Install and load an archive in an isolated temporary prefix.
    % Usage: test('test_pkg.m'); no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function restore_package(workspace, old_path, old_prefix, old_arch, old_list)
%! unwind_protect
%!     installed = pkg('list', 'ricemath-finitefieldscodes');
%!     if ~isempty(installed)
%!         pkg('unload', 'ricemath-finitefieldscodes');
%!         pkg('uninstall', '-local', 'ricemath-finitefieldscodes');
%!     end
%! unwind_protect_cleanup
%!     pkg('prefix', old_prefix, old_arch);
%!     if isfile(old_list), pkg('local_list', old_list); end
%!     path(old_path);
%!     if isfolder(workspace), rmdir(workspace, 's'); end
%! end_unwind_protect
%!endfunction

%!test
%! % Given a built MEX, the archive must install and work without checkout paths.
%! root = pwd();
%! workspace = tempname();
%! mkdir(workspace);
%! old_path = path();
%! entries = strsplit(old_path, pathsep());
%! entries = cellfun(@make_absolute_filename, entries, 'UniformOutput', false);
%! path(strjoin(entries, pathsep()));
%! [old_prefix, old_arch] = pkg('prefix');
%! old_list = pkg('local_list');
%! pkg('prefix', fullfile(workspace, 'installed'), fullfile(workspace, 'arch'));
%! pkg('local_list', fullfile(workspace, 'packages'));
%! cleanup = onCleanup(@() restore_package(workspace, old_path, old_prefix, old_arch, old_list));
%! addpath(fullfile(root, 'matlab', 'pkg'));
%! mex_file = which('ricemath_finitefieldscodes_mex');
%! archive = build_pkg(fullfile(workspace, 'build'), mex_file);
%! assert(isfile(archive));
%! remaining = dir(fullfile(workspace, 'build'));
%! assert(numel(remaining), 3);
%! contents = untar(archive, fullfile(workspace, 'inspect'));
%! for required = {'DESCRIPTION', 'INDEX', 'LICENSE-MIT', 'LICENSE-APACHE'}
%!     assert(any(cellfun(@(entry) strcmp(basename(entry), required{1}), contents)));
%! end
%! pkg('install', '-local', archive);
%! rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
%!         fileparts(mex_file));
%! clear ricemath_finitefieldscodes_mex;
%! pkg('load', 'ricemath-finitefieldscodes');
%! assert(strncmp(which('ricemath_finitefieldscodes_mex'), workspace, numel(workspace)));
%! assert(ricemath.finitefieldscodes.is_prime(17), uint32(1));
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.finitefieldscodes.version(), version{1});

%!function name = basename(entry)
%! [folder, name, extension] = fileparts(entry);
%! name = [name extension];
%!endfunction

%!test
%! % Given a checkout destination, reject it before creating any staging files.
%! addpath(fullfile(pwd(), 'matlab', 'pkg'));
%! destination = fullfile(pwd(), 'matlab', 'pkg', 'rejected-output');
%! assert(~isfolder(destination));
%! try
%!     build_pkg(destination, which('ricemath_finitefieldscodes_mex'));
%!     error('test:missing', 'Expected checkout destination rejection');
%! catch failure
%!     assert(failure.identifier, 'ricemath:package:path');
%! end
%! assert(~isfolder(destination));
