function [result, err] = hamming_decode(r, word)
% HAMMING_DECODE Hamming decoding with codeword, message and corrected bit count.
% Usage: result = ricemath.finitefieldscodes.hamming_decode(r, word);
% Inputs: r, word; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'hamming_decode', r, word);
end
