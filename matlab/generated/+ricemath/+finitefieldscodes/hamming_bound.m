function [result, err] = hamming_bound(q, n, d)
% HAMMING_BOUND Hamming upper bound on the number of codewords (dimensionless count).
% Usage: result = ricemath.finitefieldscodes.hamming_bound(q, n, d);
% Inputs: q, n, d; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'hamming_bound', q, n, d);
end
