//! Given generator helpers, route checks and deterministic sampling retain their behavior.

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
fn given_generator_when_linted_then_no_baseline_is_needed() {
    if !command_available(Command::new("ruff").arg("--version")) {
        return;
    }
    let output = Command::new("ruff")
        .args([
            "check",
            "--config",
            "tools/lint/ruff.toml",
            "tools/oracle/gen_fixtures.py",
            "--output-format",
            "concise",
        ])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Ruff failed: {error}"));
    assert!(output.status.success(), "{output:?}");
}

// Optional tools must execute successfully, including through a subprocess runner.
fn command_available(command: &mut Command) -> bool {
    command.output().is_ok_and(|output| output.status.success())
}

#[test]
fn given_unusable_linter_when_probed_then_it_is_unavailable() {
    for code in [1, 127] {
        assert!(!command_available(
            Command::new("python3")
                .args(["-I", "-c", "import sys; sys.exit(int(sys.argv[1]))"])
                .arg(code.to_string())
        ));
    }
    assert!(command_available(
        Command::new("python3").args(["-I", "-c", "pass"])
    ));
    assert!(!command_available(&mut Command::new(
        "./tools/nonexistent-generator-refactor-linter"
    )));
}

#[test]
fn given_failed_linter_when_checked_then_failure_is_reported() {
    if python_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", LINTER_CHECK])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
}

const LINTER_CHECK: &str = r#"
import runpy
from pathlib import Path
from unittest.mock import patch

module = runpy.run_path("tools/lint/check_lints.py")
check = module["ruff_pairs"]
root = Path.cwd()

class Process:
    def __init__(self, code, stdout):
        self.returncode = code
        self.stdout = stdout

    async def communicate(self):
        return self.stdout, b"tool failed"

async def launch(*args, **kwargs):
    return process

with patch.dict(check.__globals__, files=lambda _: None):
    # Keep the regression independent of repository size and installed tools.
    check.__globals__["files"] = lambda *args: [root / "tools/oracle/gen_fixtures.py"]
    with patch("shutil.which", return_value="ruff"), \
         patch("asyncio.create_subprocess_exec", side_effect=launch):
        for code in (2, 127):
            for stdout in (b"", b"[]"):
                process = Process(code, stdout)
                faults = []
                assert check(root, faults) == set()
                assert faults and str(code) in faults[0], (code, faults)
        for code in (0, 1):
            process = Process(code, b"[]")
            faults = []
            assert check(root, faults) == set() and not faults, faults
        process = Process(0, b"")
        faults = []
        assert check(root, faults) == set() and faults
        diagnostic = ('[{"filename": "%s", "code": "F401"}]'
                      % (root / "tools/oracle/gen_fixtures.py")).encode()
        process = Process(1, diagnostic)
        faults = []
        assert check(root, faults) == {("tools/oracle/gen_fixtures.py", "F401")}
        assert not faults, faults
        with patch("asyncio.create_subprocess_exec", side_effect=OSError("unusable")):
            faults = []
            assert check(root, faults) == set() and faults
    with patch("shutil.which", return_value=None):
        faults = []
        assert check(root, faults) is None and not faults
"#;

const HELPER_CHECK: &str = r#"
import ast
import random
import sys
from collections.abc import Callable
from pathlib import Path
from types import SimpleNamespace

class RouteError(Exception):
    pass

# Load only pure helpers: no sympy import, family execution, or fixture writes.
names = {
    "MismatchError", "FixtureRandom", "fmt", "kv", "fail", "out_list", "run", "add",
    "cap_value", "decoded_message", "dedupe", "header", "sym_ext_inverse", "lo", "hi",
}
tree = ast.parse(Path("tools/oracle/gen_fixtures.py").read_text())
helpers = [node for node in tree.body if isinstance(node, (ast.FunctionDef, ast.ClassDef))
           and node.name in names]
namespace = {
    "__builtins__": __builtins__, "random": random, "sys": sys,
    "Route": Callable[[], object], "Formatter": Callable[[object], str],
    "fo": SimpleNamespace(OracleError=RouteError, U64=2**64 - 1, trim=lambda a: list(a),
                          pad=lambda a, m: a + [0] * (m - len(a))),
    "brute": SimpleNamespace(BruteError=RouteError),
    "ROWS": [], "DENSE_PASS": [False], "VERSION": "1.0",
    "sympy": SimpleNamespace(__version__="test"), "ZZ": int,
}
helpers[:0] = ast.parse("from __future__ import annotations").body
exec(compile(ast.Module(body=helpers, type_ignores=[]), "<helpers>", "exec"), namespace)
run, add = namespace["run"], namespace["add"]
fail, mismatch = namespace["fail"], namespace["MismatchError"]
assert run(None) is None and run(lambda: None) is None
assert run(lambda: False) == ("ok", False)
assert run(lambda: fail("NoInverse")) == ("err", "NoInverse")
rows = namespace["ROWS"]
add("test", "routes", {}, (lambda: 7, lambda: 7, lambda: 7))
assert rows.pop() == ["test", "routes", "-", "-", "value=7", "O,S,X"]
add("test", "skip S", {}, (lambda: 0, None, lambda: 0), out=namespace["out_list"])
assert rows.pop()[-2:] == ["out=0", "O,X"]
add("test", "error", {}, (lambda: fail("NoInverse"),))
assert rows.pop()[3:] == ["NoInverse", "-", "O"]
for routes in ((None,), (lambda: 1,), (lambda: 1, lambda: 2),
               (lambda: 1, lambda: fail("NoInverse")),
               (lambda: fail("NoInverse"), lambda: fail("Overflow"))):
    try:
        add("test", "mismatch", {}, routes)
    except mismatch:
        pass
    else:
        raise AssertionError("route mismatch accepted")
namespace["DENSE_PASS"][0] = True
add("test", "drop single route", {}, (lambda: 1,))
assert rows == []
add("test", "keep dense error", {}, (lambda: fail("Overflow"),))
assert len(rows) == 1
try:
    add("test", "dense mismatch", {}, (lambda: 1, lambda: 2))
except mismatch:
    pass
else:
    raise AssertionError("dense mode accepted disagreement")
rows[:] = [["base"], ["base"], ["base"], ["new"], ["new"]]
namespace["dedupe"](2)
assert rows == [["base"], ["base"], ["new"]]
for seed in (20261201, 20261202, 0):
    actual, expected = namespace["FixtureRandom"](seed), random.Random(seed)
    for _ in range(3):
        assert actual.randrange(2**64) == expected.randrange(2**64)
        assert actual.choice([1, 3, 8, 40, 64]) == expected.choice([1, 3, 8, 40, 64])
        assert actual.sample(range(63), 5) == expected.sample(range(63), 5)
    actual.seed(seed + 1)
    expected.seed(seed + 1)
    assert actual.getstate() == expected.getstate()
cap = namespace["cap_value"]
for value in (None, [], [0, 2**64 - 1]):
    assert cap(value) is value
try:
    cap([2**64])
except RouteError as error:
    assert str(error) == "Overflow"
else:
    raise AssertionError("list overflow accepted")
for limit in (2**64 - 1, 2**128 - 1):
    assert cap(limit, limit) == limit and cap(0, limit) == 0
    try:
        cap(limit + 1, limit)
    except RouteError as error:
        assert str(error) == "Overflow"
    else:
        raise AssertionError("overflow accepted")
decoded = namespace["decoded_message"]
assert decoded(None, 3) is None
assert decoded((0b101101, 2), 3) == (0b101101, 0b101, 2)
assert decoded((0, 0), 0) == (0, 0, 0)
for polynomial, gcd in (([], [1]), ([1], [0, 1])):
    namespace["gt"] = SimpleNamespace(gf_gcdex=lambda *args: ([1], [], gcd))
    try:
        namespace["sym_ext_inverse"](polynomial, 2, [1, 1], 1)
    except RouteError as error:
        assert str(error) == "NoInverse"
    else:
        raise AssertionError("nonunit accepted")
namespace["gt"] = SimpleNamespace(gf_gcdex=lambda *args: ([1], [], [1]))
assert namespace["sym_ext_inverse"]([1], 2, [1, 0, 1], 2) == [1, 0]
assert len(namespace["header"]("date", 1)) == 4
assert len(namespace["header"]("date", 2)) == 5
"#;

#[test]
fn given_routes_when_helpers_run_then_errors_and_sampling_stay_exact() {
    if python_missing() {
        return;
    }
    let output = Command::new("python3")
        .args(["-I", "-c", HELPER_CHECK])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .unwrap_or_else(|error| panic!("Python failed: {error}"));
    assert!(output.status.success(), "{output:?}");
}
