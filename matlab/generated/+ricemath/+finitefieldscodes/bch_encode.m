function [result, err] = bch_encode(m, prim, t, message)
% BCH_ENCODE Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless).
% Usage: result = ricemath.finitefieldscodes.bch_encode(m, prim, t, message);
% Inputs: m, prim, t, message; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'bch_encode', m, prim, t, message);
end
