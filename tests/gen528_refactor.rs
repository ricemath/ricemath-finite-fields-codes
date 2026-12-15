//! Given the Go documentation generator, lint and rendered output stay exact.

#[cfg(test)]
mod common;

use std::process::Command;

#[test]
fn given_generator_when_linted_then_no_exceptions_are_needed() {
    let output = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            ".gen528/gen.py",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Ruff failed: {error}"));
    assert!(output.status.success(), "{output:?}");
}

#[test]
fn given_generator_when_rendered_then_text_and_examples_stay_exact() {
    let output = Command::new("python3")
        .args(["-I", "-c", RENDER_CHECK])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
}

const RENDER_CHECK: &str = r"
import asyncio
import builtins
import hashlib
import io
import json
import runpy
from pathlib import Path
from unittest.mock import patch

writes = {}
original_open = builtins.open

class Output(io.StringIO):
    def __init__(self, path):
        super().__init__()
        self.path = str(Path(path).absolute().relative_to(Path.cwd()))

    def close(self):
        writes[self.path] = self.getvalue()
        super().close()

def capture(path, mode='r', *args, **kwargs):
    if 'w' in mode:
        return Output(path)
    relative = str(Path(path).absolute().relative_to(Path.cwd()))
    if relative in writes:
        return io.StringIO(writes[relative])
    return original_open(path, mode, *args, **kwargs)

def write_text(path, data, **kwargs):
    writes[str(path.absolute().relative_to(Path.cwd()))] = data
    return len(data)

async def launch(*args, **kwargs):
    if Path(kwargs['cwd']).name == 'run':
        stdout = ''.join(f'@@{i}@@\nexample {i}\n' for i in range(200))
        return Process(stdout, '')
    return Process('quick start\n', '')

class Process:
    returncode = 0

    def __init__(self, stdout, stderr):
        self.stdout, self.stderr = stdout, stderr

    async def communicate(self):
        return self.stdout.encode(), self.stderr.encode()

with patch('builtins.open', side_effect=capture), \
     patch('pathlib.Path.open', autospec=True, side_effect=capture), \
     patch('pathlib.Path.write_text', autospec=True, side_effect=write_text), \
     patch('pathlib.Path.mkdir'), patch('os.makedirs'), patch('shutil.rmtree'), \
     patch('shutil.which', return_value='/usr/bin/go'), \
     patch('asyncio.create_subprocess_exec', side_effect=launch):
    namespace = runpy.run_path('.gen528/gen.py')
# Exercise subprocess edge cases without launching Go or touching outputs.
async def failed_launch(*args, **kwargs):
    process = Process('line\r\nnext\r', 'failure\r\n')
    process.returncode = 7
    return process

with patch('shutil.which', return_value='/usr/bin/go'), \
     patch('asyncio.create_subprocess_exec', side_effect=failed_launch):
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
assert namespace['unit_of']('[]int', 'erasures') == 'positions'
assert namespace['field']('nothing here', 'Inputs:') == ''
assert namespace['input_items']('plain text; `x`, a value.') == {'x': 'a value'}
writes = {key: value.replace(str(Path.cwd()), '<ROOT>') for key, value in writes.items()}
digest = hashlib.sha256(json.dumps(writes, sort_keys=True).encode()).hexdigest()
assert digest == 'f623c04f83d37eb0402c3858bfaa49f2fb867526eaec4824640f6639c558a6bc', digest
";
