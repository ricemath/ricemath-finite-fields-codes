function result = hamming_encode(r, message)
% HAMMING_ENCODE Hamming codeword bit mask with parity at power-of-two positions.
% Usage: result = ricemath.finitefieldscodes.hamming_encode(r, message);
% Inputs: r, message; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('hamming_encode', r, message);
end
