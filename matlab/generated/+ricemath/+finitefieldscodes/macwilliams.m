function [result, err] = macwilliams(q, n, k, a)
% MACWILLIAMS Dual weight distribution; writes n+1 counts and zeros remaining capacity.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'macwilliams', '__slices__', q, n, k, a);
end
