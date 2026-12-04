function [result, err] = rm_dimension(r, m)
% RM_DIMENSION Dimension of the binary Reed-Muller code RM(r,m), in bits.
% Usage: result = ricemath.finitefieldscodes.rm_dimension(r, m);
% Inputs: r, m; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rm_dimension', r, m);
end
