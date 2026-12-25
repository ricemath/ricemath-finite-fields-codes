function [result, err] = gf2m_fill_tables(m, polynomial)
% GF2M_FILL_TABLES Fill the exponent and logarithm tables of GF(2^m); each table needs 2^m entries.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'gf2m_fill_tables', '__slices__', m, polynomial);
end
