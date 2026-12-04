function [result, err] = bch_decode(m, prim, t, word)
% BCH_DECODE Bounded-distance BCH decoding of a received word (bit masks and a count).
% Usage: result = ricemath.finitefieldscodes.bch_decode(m, prim, t, word);
% Inputs: m, prim, t, word; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'bch_decode', m, prim, t, word);
end
