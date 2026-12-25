function [result, err] = rs2m_syndromes(m, polynomial, n, k, first_root, word)
% RS2M_SYNDROMES The n-k syndromes of a word over GF(2^m).
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rs2m_syndromes', '__slices__', m, polynomial, n, k, first_root, word);
end
