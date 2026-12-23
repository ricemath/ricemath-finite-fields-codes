function [result, err] = convolve_mod(field, a, b)
% CONVOLVE_MOD Exact product of two polynomials over GF(p) by the transform; `out` and `scratch` each need the next power of two at or above the product length; `out_len` is the product length.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'convolve_mod', '__slices__', field, a, b);
end
