function [result, err] = rm_generator(r, m)
% RM_GENERATOR Reed-Muller generator bit masks; `rows_len` is the written count, unused rows are zero.
% Inputs: real integer vectors for slices and scalars for other arguments.
% Outputs: columns; division q/r, decode out/errors, degree out/found;
% factors have multiplicity, len and trimmed coeffs fields.
% Errors: ricemath:finitefieldscodes:<C kind name>.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'rm_generator', '__slices__', r, m);
end
