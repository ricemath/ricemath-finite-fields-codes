function result = squarefree_factorization(field, f)
% SQUAREFREE_FACTORIZATION `squarefree_factorization`: writes padded factor entries; `out_len` counts entries.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('squarefree_factorization', '__slices__', field, f);
end
