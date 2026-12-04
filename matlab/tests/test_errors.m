function test_errors()
    % TEST_ERRORS Verify public wrappers support the two-output error form.
    % Usage: test('test_errors.m'); no inputs or outputs.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % A successful public call must return an empty error alongside its result.
%! [result, err] = ricemath.finitefieldscodes.is_prime(2);
%! assert(result, uint32(1));
%! assert(isempty(err));

%!test
%! % A C validation error must return its status and caller-owned detail.
%! [result, err] = ricemath.finitefieldscodes.hamming_encode(0, 0);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! assert(bitand(uint32(err.status), uint32(255)), uint32(1));
%! assert(err.field, 'r');
%! assert(~isempty(err.reason));
%! assert(err.message, ['invalid input r: ' err.reason]);

%!test
%! % Replay one native error of each represented kind in both public forms.
%! test_replay('errors');
