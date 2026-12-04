function result = poly_mul(field, a, b)
% POLY_MUL Product of polynomials over GF(p); `out_len` is the trimmed length.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('poly_mul', '__slices__', field, a, b);
end
