function [result, err] = qr_generators(n)
% QR_GENERATORS Both generators of the binary quadratic-residue code of length n (bit masks).
% Usage: result = ricemath.finitefieldscodes.qr_generators(n);
% Inputs: n; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'qr_generators', n);
end
