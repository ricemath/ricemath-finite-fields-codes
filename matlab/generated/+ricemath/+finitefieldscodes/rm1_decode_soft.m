function [result, err] = rm1_decode_soft(m, soft)
% RM1_DECODE_SOFT First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rm1_decode_soft', '__slices__', m, soft);
end
