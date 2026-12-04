function [result, err] = distinct_degree_factorization(field, f)
% DISTINCT_DEGREE_FACTORIZATION `distinct_degree_factorization`: writes padded factor entries; `out_len` counts entries.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'distinct_degree_factorization', '__slices__', field, f);
end
