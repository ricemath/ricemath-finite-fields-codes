function [result, err] = is_prime(n)
% IS_PRIME Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless).
% Usage: result = ricemath.finitefieldscodes.is_prime(n);
% Inputs: n; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'is_prime', n);
end
