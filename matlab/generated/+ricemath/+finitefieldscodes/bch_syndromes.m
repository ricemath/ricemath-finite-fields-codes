function result = bch_syndromes(m, prim, t, word, *out)
% BCH_SYNDROMES The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).
% Usage: result = ricemath.finitefieldscodes.bch_syndromes(m, prim, t, word, *out);
% Inputs: m, prim, t, word, *out; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('bch_syndromes', m, prim, t, word, *out);
end
