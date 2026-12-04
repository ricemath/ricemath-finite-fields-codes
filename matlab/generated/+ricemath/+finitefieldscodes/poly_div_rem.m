function [result, err] = poly_div_rem(field, a, b)
% POLY_DIV_REM Quotient and remainder of a / b over GF(p); lengths are trimmed.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'poly_div_rem', '__slices__', field, a, b);
end
