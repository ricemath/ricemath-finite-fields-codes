function [result, err] = version()
% VERSION Return the C library package version.
% Usage: result = ricemath.finitefieldscodes.version(); no inputs or errors.
% Copyright (c) 2026 Kevin J. Rice
    [result, err] = ricemath_finitefieldscodes_call(nargout, 'version');
end
