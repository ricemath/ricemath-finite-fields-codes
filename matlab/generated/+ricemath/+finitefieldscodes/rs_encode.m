function result = rs_encode(field, n, k, alpha, message)
% RS_ENCODE `rs_encode`: writes symbols and zeros the remaining capacity.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    result = ricemath_finitefieldscodes_call('rs_encode', '__slices__', field, n, k, alpha, message);
end
