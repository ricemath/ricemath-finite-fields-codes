% EXAMPLE Typical calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice

fprintf('is_prime(17) = %.12g\n', ricemath.finitefieldscodes.is_prime(17));
fprintf('poly_eval([1,2,3], 2, GF(5)) = %.12g\n', ...
        ricemath.finitefieldscodes.poly_eval(5, [1, 2, 3], 2));
fprintf('hamming_encode(3, 5) = %.12g\n', ...
        ricemath.finitefieldscodes.hamming_encode(3, 5));
fprintf('rm_dimension(1, 3) = %.12g\n', ricemath.finitefieldscodes.rm_dimension(1, 3));
fprintf('griesmer_length(2, 3, 4) = %.12g\n', ...
        ricemath.finitefieldscodes.griesmer_length(2, 3, 4));
[result, err] = ricemath.finitefieldscodes.hamming_encode(0, 0);
fprintf('error: code=%.12g name=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
