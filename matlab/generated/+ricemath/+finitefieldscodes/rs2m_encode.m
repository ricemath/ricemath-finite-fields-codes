function [result, err] = rs2m_encode(m, polynomial, n, k, first_root, message)
% RS2M_ENCODE Systematic Reed-Solomon encoding over GF(2^m); the word has n symbols, parity first; `scratch` needs 2(n-k)+1 entries.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rs2m_encode', '__slices__', m, polynomial, n, k, first_root, message);
end
