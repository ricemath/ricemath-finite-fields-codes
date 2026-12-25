function [result, err] = gf2m_add(m, polynomial, a, b)
% GF2M_ADD Sum of two symbols of GF(2^m) (bitwise exclusive or); `out` is a symbol.
% Usage: result = ricemath.finitefieldscodes.gf2m_add(m, polynomial, a, b);
% Inputs: m, polynomial, a, b; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gf2m_add', m, polynomial, a, b);
end
