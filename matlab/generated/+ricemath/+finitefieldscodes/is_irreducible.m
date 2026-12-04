function [result, err] = is_irreducible(field, f)
% IS_IRREDUCIBLE Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'is_irreducible', '__slices__', field, f);
end
