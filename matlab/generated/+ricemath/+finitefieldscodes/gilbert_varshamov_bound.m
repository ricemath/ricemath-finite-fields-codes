function [result, err] = gilbert_varshamov_bound(q, n, d)
% GILBERT_VARSHAMOV_BOUND Gilbert-Varshamov lower bound on the number of codewords (dimensionless count).
% Usage: result = ricemath.finitefieldscodes.gilbert_varshamov_bound(q, n, d);
% Inputs: q, n, d; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gilbert_varshamov_bound', q, n, d);
end
