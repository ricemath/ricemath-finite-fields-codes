//! Given the Go documentation generator, lint and rendered output stay exact.

#[cfg(test)]
mod common;
mod tool_present;
use tool_present::tool_present;

use std::process::Command;

#[cfg(unix)]
#[test]
fn given_generator_when_linted_and_rendered_then_behavior_stays_exact() {
    if !tool_present("ruff", "--version") {
        return;
    }
    if !tool_present("python3", "--version") {
        return;
    }
    let root = env!("CARGO_MANIFEST_DIR");
    let lint = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            ".gen528/gen.py",
        ])
        .current_dir(root)
        .output()
        .unwrap_or_else(|error| panic!("Ruff failed: {error}"));
    assert!(lint.status.success(), "{lint:?}");
    let output = Command::new("python3")
        .args(["-I", "-c", RENDER_CHECK])
        .current_dir(root)
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
    // Live files: the generator runs without an error and gives one example per
    // function. No digest is pinned for the live files; they change with each task.
    let live = Command::new("python3")
        .args(["-I", "-c", LIVE_CHECK])
        .current_dir(root)
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(live.status.success(), "{live:?}");
}

const RENDER_CHECK: &str = r"
import asyncio
import hashlib
import json
import runpy
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import AsyncMock, patch

writes = {}
original_read = Path.read_text

# The fixed sample stands in for the live page, so a corrected sentence does not change the digest.
SAMPLES = {'docs/pages/functions.md': 'tests/data/gen528/functions.md'}

def read_text(path, *args, **kwargs):
    relative = str(path.absolute().relative_to(Path.cwd()))
    if relative in SAMPLES:
        return original_read(Path(SAMPLES[relative]), *args, **kwargs)
    return writes[relative] if relative in writes else original_read(path, *args, **kwargs)

def write_text(path, data, **kwargs):
    writes[str(path.absolute().relative_to(Path.cwd()))] = data
    return len(data)

examples = ''.join(f'@@{i}@@\nexample {i}\n' for i in range(200)).encode()
processes = [SimpleNamespace(returncode=0, communicate=AsyncMock(return_value=(out, b'')))
             for out in (examples, b'quick start\n')]
with patch('pathlib.Path.read_text', autospec=True, side_effect=read_text), \
     patch('pathlib.Path.write_text', autospec=True, side_effect=write_text), \
     patch('pathlib.Path.mkdir'), patch('shutil.rmtree'), \
     patch('shutil.which', return_value='/usr/bin/go'), \
     patch('asyncio.create_subprocess_exec', new=AsyncMock(side_effect=processes)):
    namespace = runpy.run_path('.gen528/gen.py')
# Exercise subprocess edge cases without launching Go or touching outputs.
failed = SimpleNamespace(returncode=7, communicate=AsyncMock(
    return_value=(b'line\r\nnext\r', b'failure\r\n')))
with patch('shutil.which', return_value='/usr/bin/go'), \
     patch('asyncio.create_subprocess_exec', new=AsyncMock(return_value=failed)):
    result = asyncio.run(namespace['_run_go'](Path.cwd()))
    assert result.returncode == 7
    assert result.stdout == 'line\nnext\n' and result.stderr == 'failure\n'
with patch('shutil.which', return_value=None):
    try:
        asyncio.run(namespace['_run_go'](Path.cwd()))
    except SystemExit as error:
        assert str(error) == 'go executable not found'
    else:
        raise AssertionError('missing executable accepted')
assert len(namespace['snips']) == len(namespace['final'])
assert namespace['parse_params']('a, b []uint32, n int') == [
    ('a', '[]uint32'), ('b', '[]uint32'), ('n', 'int')]
assert namespace['signature'](None, 'AbsentFunction') is None
assert namespace['signature']('Fp', 'AbsentMethod') is None
assert namespace['gomap']('factor') == ('factor', None, 'NewFactor')
assert namespace['input_items']('plain text; `x`, a value.') == {'x': 'a value'}
writes = {key: value.replace(str(Path.cwd()), '<ROOT>') for key, value in writes.items()}
digest = hashlib.sha256(json.dumps(writes, sort_keys=True).encode()).hexdigest()
assert digest == '96f9ca807c19d1b57aa98e15609901bc37c9aaddb36e80e801950ea8d1130eb3', digest
# The Go package has Ntt, Intt and ConvolveMod, so these three must be on the page, each with an example.
assert {'ntt', 'intt', 'convolve_mod'} <= set(namespace['final'])
assert all(namespace['EX'][key] for key in ('ntt', 'intt', 'convolve_mod'))
# convolve_cyclic_mod is now in Go, with an example. ntt_root is still not in Go, so it must stay off the page.
assert 'convolve_cyclic_mod' in namespace['final'] and namespace['EX']['convolve_cyclic_mod']
assert 'ntt_root' not in set(namespace['final'])
";

const LIVE_CHECK: &str = r"
import asyncio
import re
import runpy
from pathlib import Path
from types import SimpleNamespace
from unittest.mock import AsyncMock, patch

writes = {}

def write_text(path, data, **kwargs):
    writes[str(path.absolute().relative_to(Path.cwd()))] = data
    return len(data)

calls = []

async def fake_exec(*args, **kwargs):
    # First call runs the examples: one marker per example call in the generated program.
    calls.append(args)
    if len(calls) == 1:
        program = next(text for key, text in writes.items() if key.endswith('run/main.go'))
        count = len(re.findall(r'(?m)^\tex\d+\(\)$', program))
        out = ''.join(f'@@{i}@@\nexample {i}\n' for i in range(count)).encode()
        return SimpleNamespace(returncode=0, communicate=AsyncMock(return_value=(out, b'')))
    return SimpleNamespace(returncode=0, communicate=AsyncMock(return_value=(b'quick start\n', b'')))

with patch('pathlib.Path.write_text', autospec=True, side_effect=write_text), \
     patch('pathlib.Path.mkdir'), patch('shutil.rmtree'), \
     patch('shutil.which', return_value='/usr/bin/go'), \
     patch('asyncio.create_subprocess_exec', new=AsyncMock(side_effect=fake_exec)):
    namespace = runpy.run_path('.gen528/gen.py')
snips = namespace['snips']
assert snips, 'no examples found in the live page'
program = next(text for key, text in writes.items() if key.endswith('run/main.go'))
assert len(re.findall(r'(?m)^\tex\d+\(\)$', program)) == len(snips)
assert len(snips) == len(namespace['final'])
";
