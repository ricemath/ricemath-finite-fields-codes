function [result, err] = bch_dimension(m, prim, t)
% BCH_DIMENSION BCH message length k of the narrow-sense code; out is a count (dimensionless).
% Usage: result = ricemath.finitefieldscodes.bch_dimension(m, prim, t);
% Inputs: m, prim, t; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'bch_dimension', m, prim, t);
end
