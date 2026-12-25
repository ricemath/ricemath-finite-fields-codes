function [result, err] = gf2m_pow(m, polynomial, a, e)
% GF2M_POW Power `a^e` in GF(2^m); `out` is a symbol.
% Usage: result = ricemath.finitefieldscodes.gf2m_pow(m, polynomial, a, e);
% Inputs: m, polynomial, a, e; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gf2m_pow', m, polynomial, a, e);
end
