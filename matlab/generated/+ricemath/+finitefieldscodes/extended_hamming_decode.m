function [result, err] = extended_hamming_decode(r, word)
% EXTENDED_HAMMING_DECODE Extended Hamming decoding, detecting double errors.
% Usage: result = ricemath.finitefieldscodes.extended_hamming_decode(r, word);
% Inputs: r, word; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'extended_hamming_decode', r, word);
end
