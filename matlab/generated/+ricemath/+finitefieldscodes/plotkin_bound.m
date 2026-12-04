function [result, err] = plotkin_bound(n, d)
% PLOTKIN_BOUND Binary Plotkin upper bound on the number of codewords (dimensionless count).
% Usage: result = ricemath.finitefieldscodes.plotkin_bound(n, d);
% Inputs: n, d; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'plotkin_bound', n, d);
end
