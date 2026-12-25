function [result, err] = gf2m_mul_tables(m, polynomial, exp, log, a, b)
% GF2M_MUL_TABLES Product of two symbols by the tables of `gf2m_fill_tables`; `out` is a symbol.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gf2m_mul_tables', '__slices__', m, polynomial, exp, log, a, b);
end
