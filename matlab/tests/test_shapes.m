function test_shapes()
    % TEST_SHAPES Verify every slice binding against native Rust result bits.
    % Usage: test('test_shapes.m'); no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function args = shape_args(id, v)
%! args = num2cell(v);
%! if any(id == [1, 47, 48, 52]), return; end
%! if any(id == [2, 3, 4]), args = [num2cell(v(1:4)), {v(5:end)}];
%! elseif id == 5
%!     count = v(5); args = [num2cell(v(1:4)), {v(6:5+count), v(6+count:end)}];
%! elseif any(id == [6, 7, 9, 19, 20, 44, 45, 46, 56])
%!     args = {v(1), v(2:end)};
%! elseif id == 8, args = {v(1), v(3:end), v(2)};
%! elseif any(id == [10, 12]), args = [num2cell(v(1:3)), {v(4:end)}];
%! elseif id == 13, args = {v};
%! elseif any(id == [14:18, 22])
%!     count = v(2); args = {v(1), v(3:2+count), v(3+count:end)};
%! elseif any(id == [21, 23]), args = {v(1), v(3:end), v(2)};
%! elseif id == 24
%!     a = v(2); b = v(3);
%!     args = {v(1), v(4:3+a), v(4+a:3+a+b), v(4+a+b:end)};
%! elseif id == 25
%!     count = v(2);
%!     args = {v(1), v(4:3+count), typecast(v(3), 'uint64'), v(4+count:end)};
%! elseif id == 29, args{4} = typecast(v(4), 'uint64');
%! end
%! if id == 12, args{4} = typecast(args{4}, 'uint64'); end
%!endfunction

%!function slots = shape_slots(id, result)
%! if id == 13, slots = double([result.out, uint64(result.found)]);
%! elseif id == 22, slots = [numel(result.q); double(result.q); double(result.r)];
%! elseif any(id == [4, 5]), slots = [double(result.errors); double(result.out)];
%! elseif any(id == [6:9])
%!     slots = [];
%!     for index = 1:numel(result)
%!         slots = [slots; double(result(index).multiplicity); ...
%!                  double(result(index).len); double(result(index).coeffs)];
%!     end
%! elseif id == 56
%!     slots = [typecast(result.codeword, 'double'); ...
%!              typecast(result.message, 'double'); double(result.errors)];
%! elseif any(id == [10, 12, 45, 52]), slots = typecast(result(:), 'double');
%! else, slots = double(result(:));
%! end
%! slots = slots(:);
%!endfunction

%!test
%! % Expected bits are from one native Rust fixture_results run, performed by the gate.
%! ids = [1:10, 12:25, 29, 44:48, 52, 56];
%! names = {'rs_generator', 'rs_encode', 'rs_syndromes', 'rs_decode', ...
%!          'rs_decode_erasures', 'squarefree_factorization', ...
%!          'distinct_degree_factorization', 'equal_degree_factorization', 'factor', ...
%!          'weight_distribution', 'macwilliams', 'poly_degree', 'poly_add', 'poly_sub', ...
%!          'poly_mul', 'poly_rem', 'poly_gcd', 'poly_monic', 'poly_derivative', ...
%!          'poly_scale', 'poly_div_rem', 'poly_eval', 'poly_mul_mod', 'poly_pow_mod', ...
%!          'bch_syndromes', 'is_irreducible', 'order_of_x', 'is_primitive', ...
%!          'first_irreducible', 'first_primitive', 'rm_generator', 'rm1_decode_soft'};
%! seen = zeros(size(ids));
%! file = fopen(getenv('RICEMATH_FINITE_FIELDS_CODES_RESULTS'), 'r');
%! assert(file >= 0);
%! cleanup = onCleanup(@() fclose(file));
%! while true
%!     line = fgetl(file);
%!     if ~ischar(line), break; end
%!     cols = strsplit(line, char(9));
%!     if numel(cols) < 6 || ~strcmp(cols{1}, 'R') || ~strcmp(cols{6}, '0'), continue; end
%!     id = str2double(cols{2}); index = find(ids == id);
%!     if isempty(index) || seen(index) >= 3, continue; end
%!     values = [];
%!     if ~strcmp(cols{4}, '-'), values = cellfun(@hex2num, strsplit(cols{4}, ',')); end
%!     args = shape_args(id, values);
%!     result = feval(['ricemath.finitefieldscodes.' names{index}], args{:});
%!     expected = [];
%!     if ~strcmp(cols{5}, '-'), expected = cellfun(@hex2num, strsplit(cols{5}, ',')); end
%!     actual = shape_slots(id, result);
%!     assert(typecast(actual(:), 'uint64'), typecast(expected(:), 'uint64'));
%!     if ~isstruct(result), assert(size(result, 2), 1); end
%!     bad = args;
%!     bad{1} = [1, 2; 3, 4];
%!     try
%!         feval(['ricemath.finitefieldscodes.' names{index}], bad{:});
%!         error('test:missing', 'Expected invalid_input for argument shape');
%!     catch failure
%!         assert(failure.identifier, 'ricemath:finitefieldscodes:invalid_input');
%!     end
%!     seen(index) = seen(index) + 1;
%! end
%! assert(all(seen >= 1));

%!test
%! try
%!     ricemath.finitefieldscodes.rs_encode(7, 6, 2, 3, [1, 2, 3]);
%!     error('test:missing', 'Expected invalid_input for message length');
%! catch failure
%!     assert(failure.identifier, 'ricemath:finitefieldscodes:invalid_input');
%! end
%!test
%! result = ricemath.finitefieldscodes.poly_add(2, [], []);
%! assert(size(result), [0, 1]);
%! for value = {[1, 2; 3, 4], complex([1, 2], [0, 1]), sparse([1, 2]), [1, NaN]}
%!     try
%!         ricemath.finitefieldscodes.poly_degree(value{1});
%!         error('test:missing', 'Expected invalid_input for vector');
%!     catch failure
%!         assert(failure.identifier, 'ricemath:finitefieldscodes:invalid_input');
%!     end
%! end

%!test
%! % Constant RM(0,6) spans all coordinates, including the highest uint64 bit.
%! rows = ricemath.finitefieldscodes.rm_generator(0, 6);
%! assert(rows, bitcmp(uint64(0)));
%! % x equals one modulo x+1, including at the largest uint64 exponent.
%! value = ricemath.finitefieldscodes.poly_pow_mod(2, [0, 1], intmax('uint64'), [1, 1]);
%! assert(value, uint32(1));

%!test
%! % A degree-64 product needs all 129 coefficients allowed by the C API.
%! a = zeros(1, 65); a(end) = 1;
%! product = ricemath.finitefieldscodes.poly_mul(2, a, a);
%! assert(size(product), [129, 1]);
%! assert(product(end), uint32(1));
%! assert(all(product(1:end-1) == 0));
%! % Slice functions require scalar parameters, even when supplied as vectors.
%! try
%!     ricemath.finitefieldscodes.poly_add([2, 2], [], []);
%!     error('test:missing', 'Expected invalid_input for scalar length');
%! catch failure
%!     assert(failure.identifier, 'ricemath:finitefieldscodes:invalid_input');
%! end

%!test
%! % The same exponent must retain its bits in either MATLAB integer class.
%! exponent = intmax('int64');
%! expected = ricemath.finitefieldscodes.poly_pow_mod(2, [0, 1], uint64(exponent), [1, 1, 1]);
%! actual = ricemath.finitefieldscodes.poly_pow_mod(2, [0, 1], exponent, [1, 1, 1]);
%! assert(actual, expected);
