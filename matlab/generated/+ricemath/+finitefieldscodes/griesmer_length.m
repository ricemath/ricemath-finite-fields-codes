function [result, err] = griesmer_length(q, k, d)
% GRIESMER_LENGTH Griesmer lower bound on the length of a linear code (dimensionless count).
% Usage: result = ricemath.finitefieldscodes.griesmer_length(q, k, d);
% Inputs: q, k, d; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'griesmer_length', q, k, d);
end
