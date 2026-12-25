function [result, err] = convolve_cyclic_mod(field, a, b)
% CONVOLVE_CYCLIC_MOD Cyclic convolution of two equal-length power-of-two sequences over GF(p); `out` and `scratch` each need `a_len` values; `out_len` is `a_len` (a count).
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'convolve_cyclic_mod', '__slices__', field, a, b);
end
