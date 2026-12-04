function [result, err] = rm1_decode_ml(m, word)
% RM1_DECODE_ML First-order Reed-Muller maximum-likelihood decoding of a word bit mask.
% Usage: result = ricemath.finitefieldscodes.rm1_decode_ml(m, word);
% Inputs: m, word; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rm1_decode_ml', m, word);
end
