"""Check Maven replay arguments and the Java diagnostic for unsupported functions."""

from __future__ import annotations

import argparse
import shlex
import subprocess
import tempfile
from pathlib import Path


def replay_arguments(text: str, output: str) -> list[tuple[str, ...]]:
    """Read argument tails from fixture generator commands with the given output."""
    commands = []
    for line in text.splitlines():
        if "--example fixture_results" not in line or output not in line:
            continue
        tokens = shlex.split(line, comments=True)
        if tokens[:2] != ["cargo", "run"]:
            continue
        # shlex leaves an attached redirection in one token.
        tokens = [piece for token in tokens for piece in token.replace(">", " > ").split()]
        if ">" not in tokens or tokens[tokens.index(">") + 1:] != [output]:
            continue
        for index, token in enumerate(tokens[:-1]):
            if token == "--example" and tokens[index + 1] == "fixture_results":
                commands.append(tuple(tokens[index + 2:tokens.index(">")]))
    return commands


def check(gate: str, workflow: str) -> tuple[str, ...]:
    """Require every matching gate command and the workflow command to agree."""
    expected = replay_arguments(gate, "target/python/fixture_results.tsv")
    actual = replay_arguments(workflow, "fixture_results.tsv")
    if not expected or len(set(expected)) != 1:
        raise ValueError("gate must have consistent Python fixture generator arguments")
    if len(actual) != 1 or actual[0] != expected[0]:
        raise ValueError(f"Maven replay arguments {actual} differ from gate {expected[0]}")
    return expected[0]


def self_test(gate: str, workflow: str) -> None:
    """Read an incorrect workflow copy and require the argument check to reject it."""
    arguments = check(gate, workflow)
    if not arguments:
        raise ValueError("self-test needs a bounded replay command")
    with tempfile.TemporaryDirectory() as temporary:
        copy = Path(temporary) / "maven.yml"
        lines = workflow.splitlines(keepends=True)
        for index, line in enumerate(lines):
            if replay_arguments(line, "fixture_results.tsv"):
                prefix, tail = line.split("--example fixture_results", 1)
                lines[index] = prefix + "--example fixture_results " + tail[tail.index(">"):]
        copy.write_text("".join(lines), encoding="utf-8")
        try:
            check(gate, copy.read_text(encoding="utf-8"))
        except ValueError:
            print("Maven replay self-test: unbounded workflow copy rejected")
        else:
            raise AssertionError("incorrect workflow copy passed")
    # Both commands in the gate must agree, even if the workflow matches one.
    inconsistent = gate + (
        "\ncargo run --example fixture_results -- --before 1 "
        "> target/python/fixture_results.tsv\n"
    )
    try:
        check(inconsistent, workflow)
    except ValueError:
        pass
    else:
        raise AssertionError("inconsistent gate commands passed")


def replay_test() -> None:
    """Generate the full table and require a clear Java failure at function 57."""
    with tempfile.TemporaryDirectory() as temporary:
        table = Path(temporary) / "fixture_results.tsv"
        with table.open("w", encoding="utf-8") as output:
            subprocess.run(
                ["nice", "-n", "10", "cargo", "run", "--offline", "--locked", "-j", "2",
                 "--quiet", "-p", "ricemath-finite-fields-codes-wasm",
                 "--example", "fixture_results"],
                stdout=output, check=True, timeout=30,
            )
        result = subprocess.run(
            ["java", f"-Dricemath.finite-fields-codes.lib={Path('target/release/libricemath_finite_fields_codes_capi.so').resolve()}",
             "--enable-native-access=ALL-UNNAMED", "-cp", "target/java/classes",
             "ReplayTest", str(table)],
            capture_output=True, text=True, check=False, timeout=20,
        )
        output = result.stdout + result.stderr
        message = "Unsupported replay function number 57; layout count 57; generate the table with --before 57"
        if result.returncode == 0 or message not in output:
            raise AssertionError(f"unbounded replay must fail with {message!r}:\n{output}")
        if "ArrayIndexOutOfBoundsException" in output:
            raise AssertionError(output)
        print("Java unbounded replay: rejected function 57, layout count 57, hint --before 57")


def main() -> None:
    """Compare the repository commands and optionally run regression checks."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workflow", nargs="?", type=Path, default=Path(".github/workflows/maven.yml"))
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--replay", action="store_true")
    args = parser.parse_args()
    gate = Path("tools/gate.sh").read_text(encoding="utf-8")
    workflow = args.workflow.read_text(encoding="utf-8")
    try:
        arguments = check(gate, workflow)
        print("Maven replay arguments match gate: " + " ".join(arguments))
        if args.self_test:
            self_test(gate, workflow)
        if args.replay:
            replay_test()
    except ValueError as error:
        parser.exit(1, f"Maven replay: {error}\n")


if __name__ == "__main__":
    main()
