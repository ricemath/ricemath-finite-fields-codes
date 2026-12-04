function result = ricemath_finitefieldscodes_call(name, varargin)
    % RICEMATH_FINITEFIELDSCODES_CALL Broadcast real arrays and call the MEX gateway.
    % Usage: result = ricemath_finitefieldscodes_call(name, args...);
    % Inputs: name and real integer arrays (dimensionless); outputs retain integer types.
    % Errors: ricemath:finitefieldscodes:invalid_input for invalid arrays or shapes.
    % Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin) && ischar(varargin{1}) && strcmp(varargin{1}, '__slices__')
        varargin(1) = [];
        varargin = slice_inputs(varargin);
        result = ricemath_finitefieldscodes_mex(name, varargin{:});
        return
    end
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

function args = slice_inputs(args)
    % Validate slice inputs while preserving exact nonnegative 64-bit integers.
    for index = 1:numel(args)
        value = args{index};
        if ~(isnumeric(value) || islogical(value)) || ~isreal(value) || issparse(value)
            error('ricemath:finitefieldscodes:invalid_input', 'Expected full real arrays');
        end
        if isa(value, 'int64') && all(value(:) >= 0)
            args{index} = uint64(value);
        elseif ~isa(value, 'uint64')
            args{index} = double(value);
        end
    end
end
