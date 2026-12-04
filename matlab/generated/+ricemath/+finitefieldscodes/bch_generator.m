function [result, err] = bch_generator(m, prim, t)
% BCH_GENERATOR BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless).
% Usage: result = ricemath.finitefieldscodes.bch_generator(m, prim, t);
% Inputs: m, prim, t; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'bch_generator', m, prim, t);
end
