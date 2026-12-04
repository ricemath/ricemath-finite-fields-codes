function result = count_primitive(field, m)
% COUNT_PRIMITIVE Number of monic primitive polynomials of degree m.
% Usage: result = ricemath.finitefieldscodes.count_primitive(field, m);
% Inputs: field, m; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('count_primitive', field, m);
end
