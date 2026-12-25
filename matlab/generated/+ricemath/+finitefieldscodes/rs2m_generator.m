function [result, err] = rs2m_generator(m, polynomial, parity, first_root)
% RS2M_GENERATOR Generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first; `out_len` is the coefficient count.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rs2m_generator', '__slices__', m, polynomial, parity, first_root);
end
