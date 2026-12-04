function [result, err] = ricemath_finitefieldscodes_call(outputs, name, varargin)
    % RICEMATH_FINITEFIELDSCODES_CALL Broadcast real arrays and call the MEX gateway.
    % Usage: [result, err] = ricemath_finitefieldscodes_call(outputs, name, args...);
    % Inputs: name and real integer arrays (dimensionless); outputs retain integer types.
    % Errors: ricemath:finitefieldscodes:invalid_input for invalid arrays or shapes.
    % Copyright (c) 2026 Kevin J. Rice

    if ~isempty(varargin) && ischar(varargin{1}) && strcmp(varargin{1}, '__slices__')
        varargin(1) = [];
        varargin = slice_inputs(varargin);
        [result, err] = invoke(outputs, name, varargin);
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
        value = varargin{index};
        if ~isa(value, 'uint64')
            value = double(value);
        end
        varargin{index} = bsxfun(@plus, value, zeros(shape, 'like', value));
    end
    [result, err] = invoke(outputs, name, varargin);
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

function [result, err] = invoke(outputs, name, args)
    % Translate the caller-owned C diagnostic to the selected public error form.
    [result, err] = ricemath_finitefieldscodes_mex(name, args{:});
    if isempty(err)
        return
    end
    switch err.kind_name
        case 'invalid_input'
            message = ['invalid input ' err.field ': ' err.reason];
        case 'buffer_too_small'
            message = sprintf('output %s is too short: %.17g entries needed', ...
                              err.field, err.expected);
        case 'no_inverse'
            message = 'no inverse';
        case 'no_value'
            message = ['no value: ' err.reason];
        case 'overflow'
            message = ['overflow: ' err.reason];
        case 'decoding_failure'
            message = 'no codeword within the correction radius';
        otherwise
            message = err.reason;
    end
    err.message = message;
    if outputs < 2
        error(['ricemath:finitefieldscodes:' err.kind_name], '%s', message);
    end
end
