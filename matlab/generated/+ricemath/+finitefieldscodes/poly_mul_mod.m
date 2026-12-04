function [result, err] = poly_mul_mod(field, a, b, m)
% POLY_MUL_MOD Product a * b modulo m over GF(p); `out_len` is the trimmed length.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'poly_mul_mod', '__slices__', field, a, b, m);
end
