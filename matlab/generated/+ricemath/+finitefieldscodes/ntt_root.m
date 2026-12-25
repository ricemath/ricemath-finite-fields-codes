function [result, err] = ntt_root(field, n)
% NTT_ROOT Root of unity of order `n` for the transform over GF(p); `out` is a field element.
% Usage: result = ricemath.finitefieldscodes.ntt_root(field, n);
% Inputs: field, n; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'ntt_root', field, n);
end
