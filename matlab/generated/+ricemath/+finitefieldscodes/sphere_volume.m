function [result, err] = sphere_volume(q, n, r)
% SPHERE_VOLUME Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count).
% Usage: result = ricemath.finitefieldscodes.sphere_volume(q, n, r);
% Inputs: q, n, r; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'sphere_volume', q, n, r);
end
