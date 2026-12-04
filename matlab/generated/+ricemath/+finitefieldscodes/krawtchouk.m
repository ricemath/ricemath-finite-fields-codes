function result = krawtchouk(q, n, j, x)
% KRAWTCHOUK Krawtchouk value in signed high and unsigned low halves.
% Usage: result = ricemath.finitefieldscodes.krawtchouk(q, n, j, x);
% Inputs: q, n, j, x; real integer arrays, counts or bit masks (dimensionless).
% Outputs: exact integer arrays; structs retain C field names.
% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('krawtchouk', q, n, j, x);
end
