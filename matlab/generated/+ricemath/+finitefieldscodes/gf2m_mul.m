function [result, err] = gf2m_mul(m, polynomial, a, b)
% GF2M_MUL Product of two symbols of GF(2^m) modulo the field polynomial; `out` is a symbol.
% Usage: result = ricemath.finitefieldscodes.gf2m_mul(m, polynomial, a, b);
% Inputs: m, polynomial, a, b; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gf2m_mul', m, polynomial, a, b);
end
