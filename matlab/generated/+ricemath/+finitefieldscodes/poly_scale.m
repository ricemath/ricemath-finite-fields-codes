function result = poly_scale(field, a, c)
% POLY_SCALE Scale a polynomial by a constant over GF(p); `out_len` is the trimmed length.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('poly_scale', '__slices__', field, a, c);
end
