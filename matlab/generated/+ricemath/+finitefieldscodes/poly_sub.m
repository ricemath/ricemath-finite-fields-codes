function [result, err] = poly_sub(field, a, b)
% POLY_SUB Difference of polynomials over GF(p); `out_len` is the trimmed length.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'poly_sub', '__slices__', field, a, b);
end
