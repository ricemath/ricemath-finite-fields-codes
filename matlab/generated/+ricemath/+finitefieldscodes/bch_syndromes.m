function [result, err] = bch_syndromes(m, prim, t, word)
% BCH_SYNDROMES The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless).
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'bch_syndromes', '__slices__', m, prim, t, word);
end
