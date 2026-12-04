function [result, err] = count_irreducible(field, m)
% COUNT_IRREDUCIBLE Number of monic irreducibles of degree m, as low and high 64-bit halves.
% Usage: result = ricemath.finitefieldscodes.count_irreducible(field, m);
% Inputs: field, m; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'count_irreducible', field, m);
end
