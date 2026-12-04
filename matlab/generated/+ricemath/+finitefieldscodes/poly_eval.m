function [result, err] = poly_eval(field, a, x)
% POLY_EVAL Evaluate a polynomial at x over GF(p).
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'poly_eval', '__slices__', field, a, x);
end
