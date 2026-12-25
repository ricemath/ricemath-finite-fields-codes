function [result, err] = rs2m_decode_bytes(m, polynomial, n, k, first_root, word, erasures)
% RS2M_DECODE_BYTES Reed-Solomon decoding on bytes over GF(2^8) with erasure positions; `scratch` needs 8(n-k+1) entries; `out_errors` counts corrected symbols.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rs2m_decode_bytes', '__slices__', m, polynomial, n, k, first_root, word, erasures);
end
