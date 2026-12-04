function [result, err] = rm_encode(r, m, message)
% RM_ENCODE Reed-Muller encoding of message bits into a codeword bit mask.
% Usage: result = ricemath.finitefieldscodes.rm_encode(r, m, message);
% Inputs: r, m, message; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rm_encode', r, m, message);
end
