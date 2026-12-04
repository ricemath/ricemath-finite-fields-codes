function [result, err] = poly_degree(a)
% POLY_DEGREE Degree of a polynomial; found is 0 for the zero polynomial (dimensionless).
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'poly_degree', '__slices__', a);
end
