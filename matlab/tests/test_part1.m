function test_part1()
    % TEST_PART1 Verify scalar bindings, broadcasting, diagnostics and discovery.
    % Usage: test('test_part1.m'); no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Expected result bits come from the native Rust fixture_results run in the gate.
%! file = fopen(getenv('RICEMATH_FINITE_FIELDS_CODES_RESULTS'), 'r');
%! assert(file >= 0);
%! cleanup = onCleanup(@() fclose(file));
%! names = {'is_prime', 'bch_dimension', 'hamming_syndrome'};
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! all_names = strsplit(strtrim(listing));
%! seen = false(size(names));
%! while true
%!     line = fgetl(file);
%!     if ~ischar(line), break; end
%!     cols = strsplit(line, char(9));
%!     if numel(cols) < 6 || ~strcmp(cols{1}, 'R'), continue; end
%!     % Native function numbers use the stable wasm FUNCTION_NAMES order.
%!     native = {'0', '27', '40'};
%!     for index = 1:numel(names)
%!         if seen(index) || ~strcmp(cols{2}, native{index}) || ~strcmp(cols{6}, '0')
%!             continue;
%!         end
%!         args = strsplit(cols{4}, ',');
%!         values = cellfun(@(x) hex2num(x), args);
%!         if index == 3, values(2) = double(typecast(values(2), 'uint64')); end
%!         args = num2cell(values);
%!         result = feval(['ricemath.finitefieldscodes.' names{index}], args{:});
%!         assert(typecast(double(result), 'uint64'), typecast(hex2num(cols{5}), 'uint64'));
%!         seen(index) = true;
%!     end
%! end
%! assert(all(seen));
%! for index = 1:numel(all_names)
%!     assert(exist(fullfile('matlab/generated/+ricemath/+finitefieldscodes', ...
%!                          [all_names{index} '.m']), 'file'), 2);
%! end

%!test
%! assert(double(ricemath.finitefieldscodes.is_prime([2, 4; 5, 6])), [1, 0; 1, 0]);
%! assert(size(ricemath.finitefieldscodes.hamming_syndrome(3, zeros(2, 3))), [2, 3]);
%! assert(size(ricemath.finitefieldscodes.hamming_syndrome([3; 3], zeros(1, 3))), [2, 3]);
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.finitefieldscodes.version(), version{1});

%!error <r> ricemath.finitefieldscodes.hamming_encode(0, 0)

%!test
%! try
%!     ricemath.finitefieldscodes.hamming_encode(0, 0);
%!     error('test:missing', 'Expected invalid_input');
%! catch failure
%!     assert(failure.identifier, 'ricemath:finitefieldscodes:invalid_input');
%! end

%!test
%! words = ricemath.finitefieldscodes.hamming_encode(3, [0, 1; 2, 3]);
%! decoded = ricemath.finitefieldscodes.hamming_decode(3, double(words));
%! assert(size(decoded), size(words));
%! assert(reshape([decoded.codeword], size(words)), words);
%! assert(all([decoded.errors] == 0));
%! assert(isempty(ricemath.finitefieldscodes.is_prime(zeros(0, 2))));
%! [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(listing));
%! assert(sort(ricemath_finitefieldscodes_mex('functions')), sort(names(:)));
