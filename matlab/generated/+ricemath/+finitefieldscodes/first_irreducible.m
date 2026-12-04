function [result, err] = first_irreducible(field, m)
% FIRST_IRREDUCIBLE First monic irreducible of degree m; out holds coefficients, `out_len` the written count.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'first_irreducible', '__slices__', field, m);
end
