function [result, err] = singleton_bound(q, n, d)
% SINGLETON_BOUND Singleton upper bound on the number of codewords (dimensionless count).
% Usage: result = ricemath.finitefieldscodes.singleton_bound(q, n, d);
% Inputs: q, n, d; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'singleton_bound', q, n, d);
end
