function [result, err] = rs_syndromes(field, n, k, alpha, word)
% RS_SYNDROMES `rs_syndromes`: writes symbols and zeros the remaining capacity.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rs_syndromes', '__slices__', field, n, k, alpha, word);
end
