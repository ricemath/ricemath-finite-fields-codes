//! Given the Go documentation generator, lint and rendered output stay exact.

#[cfg(test)]
mod common;

use std::process::Command;

// Tests of the repository tools need Python 3. They skip with a reason when it is missing.
fn python_missing() -> bool {
    let found = Command::new("python3")
        .args(["-I", "-c", "pass"])
        .output()
        .is_ok_and(|output| output.status.success());
    if !found {
        eprintln!("skipped: python3 is not available");
    }
    !found
}

#[test]
fn given_generator_when_linted_and_rendered_then_behavior_stays_exact() {
    if python_missing() {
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

def read_text(path, *args, **kwargs):
    relative = str(path.absolute().relative_to(Path.cwd()))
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
assert digest == '91fc8c4cbc49401bb88d93a07e2ed11034eddf283a2119ad82323ea42f39e0c0', digest
";
