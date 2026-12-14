function test_docs(document)
    % TEST_DOCS Check the documented script, output and complete API inventory.
    % Usage: test_docs(document); defaults to docs/matlab.md.
    % Copyright (c) 2026 Kevin J. Rice

    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fullfile(root, 'matlab', 'examples', 'example.m');
    source = regexp(document, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(source), 'Missing MATLAB example block');
    assert(source{1}, fileread(script));
    expected = regexp(document, ...
                      ['<!-- expected output of matlab/examples/example.m -->\n' ...
                       '```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing expected output block');
    actual = evalc('eval(fileread(script))');
    want = strsplit(expected{1}, char(10), 'CollapseDelimiters', false);
    got = strsplit(actual, char(10), 'CollapseDelimiters', false);
    assert(numel(got), numel(want), 'Example output line count differs');
    for index = 1:numel(want)
        assert(strcmp(got{index}, want{index}), ...
               sprintf('Example output line %d: expected <%s>, got <%s>', ...
                       index, want{index}, got{index}));
    end
    % Each function example block is run; its output must equal the text block after it.
    pairs = regexp(document, ...
                   '```octave\n([\s\S]*?)```\n\nPrinted result:\n\n```text\n([\s\S]*?)```', ...
                   'tokens');
    assert(~isempty(pairs), 'Missing function example blocks');
    for index = 1:numel(pairs)
        shown = evalc(pairs{index}{1});
        assert(strcmp(shown, pairs{index}{2}), ...
               sprintf('Function example %d: expected <%s>, got <%s>', ...
                       index, pairs{index}{2}, shown));
    end
    names = ricemath_finitefieldscodes_mex('functions');
    [status, listing] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    assert(sort(names(:)), sort(strsplit(strtrim(listing))(:)));
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['`rm_finitefieldscodes_' names{index} '`'])), ...
               ['Missing documented export: ' names{index}]);
    end
end

%!test
%! % Given the document, running the example must reproduce both fenced blocks.
%! test_docs();

%!test
%! % Given a changed output line, the comparison must identify that line.
%! document = fileread('docs/matlab.md');
%! document = strrep(document, 'is_prime(17) = 1', 'is_prime(17) = changed');
%! try
%!     test_docs(document);
%!     error('test:missing', 'Expected output mismatch');
%! catch failure
%!     assert(~isempty(strfind(failure.message, 'Example output line 1:')));
%! end
