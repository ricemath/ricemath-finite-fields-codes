function result = ricemath_finitefieldscodes_call(name, varargin)
    % RICEMATH_FINITEFIELDSCODES_CALL Broadcast real arrays and call the MEX gateway.
    % Usage: result = ricemath_finitefieldscodes_call(name, args...);
    % Inputs: name and real integer arrays (dimensionless); outputs retain integer types.
    % Errors: ricemath:finitefieldscodes:invalid_input for invalid arrays or shapes.
    % Copyright (c) 2026 Kevin J. Rice

    shape = [1, 1];
    for index = 1:numel(varargin)
        if ~(isnumeric(varargin{index}) || islogical(varargin{index})) || ...
                ~isreal(varargin{index}) || issparse(varargin{index})
            error('ricemath:finitefieldscodes:invalid_input', 'Expected full real arrays');
        end
        try
            shape = size(bsxfun(@plus, zeros(shape), zeros(size(varargin{index}))));
        catch
            error('ricemath:finitefieldscodes:invalid_input', 'Incompatible array shapes');
        end
    end
    for index = 1:numel(varargin)
        varargin{index} = bsxfun(@plus, double(varargin{index}), zeros(shape));
    end
    result = ricemath_finitefieldscodes_mex(name, varargin{:});
end
