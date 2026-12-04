function result = extended_hamming_encode(r, message)
% EXTENDED_HAMMING_ENCODE Extended Hamming codeword bit mask with overall parity.
% Usage: result = ricemath.finitefieldscodes.extended_hamming_encode(r, message);
% Inputs: r, message; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('extended_hamming_encode', r, message);
end
