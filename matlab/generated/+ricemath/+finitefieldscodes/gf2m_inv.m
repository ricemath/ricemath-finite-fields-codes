function [result, err] = gf2m_inv(m, polynomial, a)
% GF2M_INV Inverse of a non-zero symbol of GF(2^m); `out` is a symbol.
% Usage: result = ricemath.finitefieldscodes.gf2m_inv(m, polynomial, a);
% Inputs: m, polynomial, a; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gf2m_inv', m, polynomial, a);
end
