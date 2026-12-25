function test_replay(mode)
    % TEST_REPLAY Compare public wrapper results with native fixture bit patterns.
    % Usage: test_replay(); or test_replay('errors') for one row per error kind.
    % Copyright (c) 2026 Kevin J. Rice

    if nargin == 0
        mode = 'all';
    end
    path = getenv('RICEMATH_FINITE_FIELDS_CODES_RESULTS');
    assert(~isempty(path), 'RICEMATH_FINITE_FIELDS_CODES_RESULTS must name native results');
    file = fopen(path, 'r');
    assert(file >= 0, 'Cannot open RICEMATH_FINITE_FIELDS_CODES_RESULTS');
    cleanup = onCleanup(@() fclose(file));
    names = native_names();
    seen = false(size(names));
    kinds = [];
    problems = {};
    rows = 0;
    started = tic();
    while true
        line = fgetl(file);
        assert(ischar(line), 'Missing END count');
        if strncmp(line, 'END ', 4)
            assert(str2double(line(5:end)), rows);
            assert(~ischar(fgetl(file)), 'Data after END');
            break
        end
        cols = strsplit(line, char(9));
        assert(numel(cols) == 7 && strcmp(cols{1}, 'R'), 'Malformed native row');
        rows = rows + 1;
        id = str2double(cols{2});
        name = names{id + 1};
        seen(id + 1) = true;
        kind = bitand(str2double(cols{6}), 255);
        if strcmp(mode, 'errors') && (kind == 0 || any(kinds == kind))
            continue
        end
        try
            replay_row(id, name, cols, strcmp(mode, 'errors'));
        catch failure
            problems{end + 1} = sprintf('line %d, %s: %s', rows, name, failure.message);
        end
        kinds = union(kinds, kind);
    end
    % Lock the native producer coverage against every computational wrapper.
    assert(isempty(names(~seen)), 'Native producer is missing bound functions');
    if strcmp(mode, 'errors')
        assert(kinds, [1, 4, 5, 6]);
    end
    fprintf('Octave replay: %d rows, %d functions, %d differences, %.3f seconds\n', ...
            rows, sum(seen), numel(problems), toc(started));
    for index = 1:min(10, numel(problems))
        fprintf('%s\n', problems{index});
    end
    assert(isempty(problems), 'Native fixture replay differs');
end

function replay_row(id, name, cols, both_forms)
    % Invoke the public wrapper and compare the available native detail field.
    args = replay_args(id, hex_values(cols{4}));
    call = ['ricemath.finitefieldscodes.' name];
    [result, err] = feval(call, args{:});
    status = str2double(cols{6});
    if status == 0
        assert(isempty(err));
        actual = replay_slots(id, result);
        expected = hex_values(cols{5});
        assert(typecast(actual(:), 'uint64'), typecast(expected(:), 'uint64'));
    else
        assert(isempty(result));
        assert(double(err.status), status);
        labels = {'invalid_input', 'buffer_too_small', 'no_inverse', ...
                  'no_value', 'overflow', 'decoding_failure'};
        assert(err.kind_name, labels{bitand(status, 255)});
        assert(err.field, strrep(cols{7}, '-', ''));
        assert(err.set, uint32(0));
        assert(~isempty(err.reason));
        assert(~isempty(err.message));
        if both_forms
            try
                feval(call, args{:});
                error('test:missing', 'Expected the single-output form to throw');
            catch failure
                assert(failure.identifier, ['ricemath:finitefieldscodes:' err.kind_name]);
                assert(failure.message, err.message);
            end
        end
    end
end

function values = hex_values(text)
    % A dash denotes an empty slot list, including empty successful results.
    values = [];
    if ~strcmp(text, '-')
        values = cellfun(@hex2num, strsplit(text, ','));
    end
end

function names = native_names()
    % Stable numbering of the native fixture producer, independent of C order.
    names = {'is_prime', 'rs_generator', 'rs_encode', 'rs_syndromes', 'rs_decode', ...
             'rs_decode_erasures', 'squarefree_factorization', ...
             'distinct_degree_factorization', 'equal_degree_factorization', 'factor', ...
             'weight_distribution', 'krawtchouk', 'macwilliams', 'poly_degree', ...
             'poly_add', 'poly_sub', 'poly_mul', 'poly_rem', 'poly_gcd', 'poly_monic', ...
             'poly_derivative', 'poly_scale', 'poly_div_rem', 'poly_eval', ...
             'poly_mul_mod', 'poly_pow_mod', 'bch_generator', 'bch_dimension', ...
             'bch_encode', 'bch_syndromes', 'qr_generators', 'cyclic_encode', 'bch_decode', ...
             'sphere_volume', 'singleton_bound', 'hamming_bound', ...
             'gilbert_varshamov_bound', 'plotkin_bound', 'griesmer_length', ...
             'hamming_encode', 'hamming_syndrome', 'hamming_decode', ...
             'extended_hamming_encode', 'extended_hamming_decode', 'is_irreducible', ...
             'order_of_x', 'is_primitive', 'first_irreducible', 'first_primitive', ...
             'count_irreducible', 'count_primitive', 'rm_dimension', 'rm_generator', ...
             'rm_encode', 'rm_decode', 'rm1_decode_ml', 'rm1_decode_soft', 'ntt', 'intt', ...
             'convolve_mod', 'ntt_root', 'convolve_cyclic_mod'};
    bound = ricemath_finitefieldscodes_mex('functions');
    % The GF(2^m) and Reed-Solomon functions are replayed by test_gf2m_rs2m.m, not by the producer.
    extra = {'gf2m_add', 'gf2m_mul', 'gf2m_pow', 'gf2m_inv', 'gf2m_fill_tables', ...
             'gf2m_mul_tables', 'rs2m_generator', 'rs2m_encode', 'rs2m_syndromes', ...
             'rs2m_decode', 'rs2m_encode_bytes', 'rs2m_syndromes_bytes', 'rs2m_decode_bytes'};
    assert(sort([names, extra, {'version'}])', sort(bound));
end

%!test
%! test_replay();

%!test
%! original = getenv('RICEMATH_FINITE_FIELDS_CODES_RESULTS');
%! cleanup = onCleanup(@() setenv('RICEMATH_FINITE_FIELDS_CODES_RESULTS', original));
%! setenv('RICEMATH_FINITE_FIELDS_CODES_RESULTS', '');
%! try
%!     test_replay();
%!     error('test:missing', 'Expected missing environment error');
%! catch failure
%!     assert(~isempty(strfind(failure.message, 'RICEMATH_FINITE_FIELDS_CODES_RESULTS')));
%! end

function args = replay_args(id, v)
    args = word_args(id, v);
    if any(id == [1, 47, 48, 52])
        return
    end
    if any(id == [2, 3, 4])
        args = [num2cell(v(1:4)), {v(5:end)}];
    elseif id == 5
        count = v(5);
        args = [num2cell(v(1:4)), {v(6:5 + count), v(6 + count:end)}];
    elseif any(id == [6, 7, 9, 19, 20, 44, 45, 46, 56])
        args = {v(1), v(2:end)};
    elseif id == 8
        args = {v(1), v(3:end), v(2)};
    elseif any(id == [10, 12])
        args = [num2cell(v(1:3)), {v(4:end)}];
    elseif id == 13
        args = {v};
    elseif any(id == [14:18, 22, 59, 61])
        count = v(2);
        args = {v(1), v(3:2 + count), v(3 + count:end)};
    elseif any(id == [21, 23, 57, 58])
        args = {v(1), v(3:end), v(2)};
    elseif id == 24
        a = v(2);
        b = v(3);
        args = {v(1), v(4:3 + a), v(4 + a:3 + a + b), v(4 + a + b:end)};
    elseif id == 25
        count = v(2);
        args = {v(1), v(4:3 + count), typecast(v(3), 'uint64'), v(4 + count:end)};
    elseif id == 29
        args{4} = typecast(v(4), 'uint64');
    end
    if id == 12
        args{4} = typecast(args{4}, 'uint64');
    end
end

function slots = replay_slots(id, result)
    if any(id == [11, 33:37, 49])
        hi = result.hi;
        if isa(hi, 'int64')
            hi = typecast(hi, 'uint64');
        end
        slots = typecast([hi; result.lo], 'double');
    elseif id == 30
        slots = typecast([result.g1; result.g2], 'double');
    elseif any(id == [26, 28, 31, 38, 39, 42, 50, 53])
        slots = typecast(result, 'double');
    elseif id == 13
        slots = double([result.out, uint64(result.found)]);
    elseif id == 22
        slots = [numel(result.q); double(result.q); double(result.r)];
    elseif any(id == [4, 5])
        slots = [double(result.errors); double(result.out)];
    elseif any(id == [6:9])
        slots = [];
        for index = 1:numel(result)
            slots = [slots; double(result(index).multiplicity); ...
                     double(result(index).len); double(result(index).coeffs)];
        end
    elseif any(id == [32, 41, 43, 54:56])
        slots = [typecast(result.codeword, 'double'); ...
                 typecast(result.message, 'double'); double(result.errors)];
    elseif any(id == [10, 12, 45, 52])
        slots = typecast(result(:), 'double');
    else
        slots = double(result(:));
    end
    slots = slots(:);
end

function args = word_args(id, v)
    % Word slots contain uint64 bit patterns rather than numeric doubles.
    args = num2cell(v);
    if any(id == [28, 29, 32])
        args{4} = typecast(v(4), 'uint64');
    end
    if id == 31
        args{2} = typecast(v(2), 'uint64');
        args{3} = typecast(v(3), 'uint64');
    end
    if any(id == [38:43, 55])
        args{end} = typecast(v(end), 'uint64');
    end
    if any(id == [53, 54])
        args{3} = typecast(v(3), 'uint64');
    end
end
