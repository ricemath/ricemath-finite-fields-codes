function test_gf2m_rs2m(header)
    % TEST_GF2M_RS2M Replay tests/data/rs_gf2m.tsv and check the C header coverage.
    % Usage: test('test_gf2m_rs2m.m'); with a header text, check that text instead.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 1
        check_coverage(header);
        return
    end
    rows = strsplit(fileread(fullfile(root, 'tests', 'data', 'rs_gf2m.tsv')), char(10));
    for index = 1:numel(rows)
        if isempty(rows{index}) || rows{index}(1) == '#' || strncmp(rows{index}, 'kind', 4)
            continue
        end
        replay_row(strsplit(rows{index}, char(9), 'CollapseDelimiters', false));
    end
end

function values = list(text)
    % Parse a comma list; a dash is the empty list.
    if strcmp(text, '-')
        values = [];
    else
        values = str2double(strsplit(text, ','));
    end
end

function replay_row(c)
    % Run one data row through the public functions.
    kind = c{1};
    m = str2double(c{2});
    poly = str2double(c{3});
    fr = str2double(c{4});
    n = str2double(c{5});
    k = str2double(c{6});
    switch kind
        case 'mul'
            got = ff('gf2m_mul', m, poly, str2double(c{7}), str2double(c{8}));
            assert(double(got), str2double(c{9}));
        case 'inv'
            assert(double(ff('gf2m_inv', m, poly, str2double(c{7}))), str2double(c{9}));
        case 'pow'
            got = ff('gf2m_pow', m, poly, str2double(c{7}), uint64(str2double(c{8})));
            assert(double(got), str2double(c{9}));
        case 'gen'
            assert(double(ff('rs2m_generator', m, poly, n - k, fr))', list(c{9}));
        case 'enc'
            assert(double(ff('rs2m_encode', m, poly, n, k, fr, list(c{7})))', list(c{9}));
            if m == 8
                got = ff('rs2m_encode_bytes', m, poly, n, k, fr, list(c{7}));
                assert(double(got)', list(c{9}));
            end
        case 'syn'
            assert(double(ff('rs2m_syndromes', m, poly, n, k, fr, list(c{7})))', list(c{9}));
        case 'dec'
            replay_decode(c, m, poly, [n, k, fr]);
    end
end

function replay_decode(c, m, poly, code)
    % Decode one row; FAIL must raise decoding_failure.
    erasures = list(c{8});
    if strcmp(c{9}, 'FAIL')
        [result, err] = ff('rs2m_decode', m, poly, code(1), code(2), code(3), list(c{7}), erasures);
        assert(isempty(result));
        assert(err.kind_name, 'decoding_failure');
        return
    end
    got = ff('rs2m_decode', m, poly, code(1), code(2), code(3), list(c{7}), erasures);
    assert(double(got.out)', list(c{9}));
    if m == 8
        got = ff('rs2m_decode_bytes', m, poly, code(1), code(2), code(3), list(c{7}), erasures);
        assert(double(got.out)', list(c{9}));
    end
end

function check_coverage(header)
    % Every header function must be in the MEX table and have a public function.
    names = regexp(header, 'rm_finitefieldscodes_(\w+)\(', 'tokens');
    available = ricemath_finitefieldscodes_mex('functions');
    skip = {'error_kind', 'error_kind_name', 'version'};
    for index = 1:numel(names)
        name = names{index}{1};
        if any(strcmp(name, skip))
            continue
        end
        assert(any(strcmp(name, available)), ['Missing from the MATLAB folder: ' name]);
    end
end

%!test
%! % Given the reference rows, when each is run, then the result equals the out column.
%! test_gf2m_rs2m();

%!test
%! % Given the C header, when the coverage check runs, then every function is present.
%! test_gf2m_rs2m(fileread('capi/include/ricemath_finitefieldscodes.h'));

%!test
%! % Given a header with an extra function, when checked, then the test names it.
%! try
%!     test_gf2m_rs2m('int32_t rm_finitefieldscodes_gf2m_nothing(void);');
%!     error('test:missing', 'Expected a coverage failure');
%! catch failure
%!     assert(~isempty(strfind(failure.message, 'gf2m_nothing')));
%! end

%!test
%! % Given an invalid symbol, when gf2m_mul runs, then the caller gets invalid_input.
%! [result, err] = ricemath.finitefieldscodes.gf2m_mul(4, 19, 99, 1);
%! assert(isempty(result));
%! assert(err.kind_name, 'invalid_input');
%! try
%!     ricemath.finitefieldscodes.gf2m_inv(4, 19, 0);
%!     error('test:missing', 'Expected an error');
%! catch failure
%!     assert(failure.identifier, 'ricemath:finitefieldscodes:no_inverse');
%! end

function varargout = ff(name, varargin)
    % Call one public function by name.
    [varargout{1:max(nargout, 1)}] = feval(['ricemath.finitefieldscodes.' name], varargin{:});
end
