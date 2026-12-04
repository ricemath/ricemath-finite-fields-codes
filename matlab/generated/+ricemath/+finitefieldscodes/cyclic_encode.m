function [result, err] = cyclic_encode(n, g, message)
% CYCLIC_ENCODE Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).
% Usage: result = ricemath.finitefieldscodes.cyclic_encode(n, g, message);
% Inputs: n, g, message; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'cyclic_encode', n, g, message);
end
