function [result, err] = ntt(field, data, root)
% NTT Number-theoretic transform of `data` over GF(p) with a primitive root of unity; `out_len` is the length of the result (a count).
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'ntt', '__slices__', field, data, root);
end
