function result = rm_decode(r, m, word)
% RM_DECODE Reed-Muller majority decoding with codeword, message and differing bit count.
% Usage: result = ricemath.finitefieldscodes.rm_decode(r, m, word);
% Inputs: r, m, word; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('rm_decode', r, m, word);
end
