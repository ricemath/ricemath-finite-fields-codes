"""Check Maven replay arguments and the Java diagnostic for unsupported functions."""

from __future__ import annotations

import argparse
import asyncio
import shlex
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
        for index, argument in enumerate(tokens[:-1]):
            if argument == "--example" and tokens[index + 1] == "fixture_results":
                commands.append(tuple(tokens[index + 2:tokens.index(">")]))
    return commands


def check(gate: str, workflow: str) -> tuple[str, ...]:
    """Require every matching gate command and the workflow command to agree."""
    expected = replay_arguments(gate, "target/python/fixture_results.tsv")
    actual = replay_arguments(workflow, "fixture_results.tsv")
    if not expected or len(set(expected)) != 1:
        message = "gate must have consistent Python fixture generator arguments"
        raise ValueError(message)
    if len(actual) != 1 or actual[0] != expected[0]:
        message = f"Maven replay arguments {actual} differ from gate {expected[0]}"
        raise ValueError(message)
    return expected[0]


def self_test(gate: str, workflow: str) -> None:
    """Read an incorrect workflow copy and require the argument check to reject it."""
    arguments = check(gate, workflow)
    if not arguments:
        message = "self-test needs a bounded replay command"
        raise ValueError(message)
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
            message = "incorrect workflow copy passed"
            raise AssertionError(message)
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
        message = "inconsistent gate commands passed"
        raise AssertionError(message)


async def replay_test(library: Path) -> None:
    """Generate the full table and require a clear Java failure at function 57."""
    with tempfile.TemporaryDirectory() as temporary:
        table = Path(temporary) / "fixture_results.tsv"
        with table.open("w", encoding="utf-8") as output:
            generator = await asyncio.create_subprocess_exec(
                "nice", "-n", "10", "cargo", "run", "--offline", "--locked", "-j", "2",
                "--quiet", "-p", "ricemath-finite-fields-codes-wasm",
                "--example", "fixture_results", stdout=output,
            )
            try:
                status = await asyncio.wait_for(generator.wait(), timeout=30)
            finally:
                if generator.returncode is None:
                    generator.kill()
                    await generator.wait()
            if status != 0:
                message = f"fixture generator failed with status {status}"
                raise AssertionError(message)
        replay = await asyncio.create_subprocess_exec(
            "java", f"-Dricemath.finite-fields-codes.lib={library}",
            "--enable-native-access=ALL-UNNAMED", "-cp", "target/java/classes",
            "ReplayTest", str(table), stdout=asyncio.subprocess.PIPE,
            stderr=asyncio.subprocess.STDOUT,
        )
        try:
            stdout, _ = await asyncio.wait_for(replay.communicate(), timeout=20)
        finally:
            if replay.returncode is None:
                replay.kill()
                await replay.wait()
        output = stdout.decode("utf-8")
        message = ("Unsupported replay function number 57; layout count 57; "
                   "generate the table with --before 57")
        if replay.returncode == 0 or message not in output:
            failure = f"unbounded replay must fail with {message!r}:\n{output}"
            raise AssertionError(failure)
        if "ArrayIndexOutOfBoundsException" in output:
            raise AssertionError(output)
        print("Java unbounded replay: rejected function 57, layout count 57, hint --before 57")


def main() -> None:
    """Compare the repository commands and optionally run regression checks."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "workflow", nargs="?", type=Path, default=Path(".github/workflows/maven.yml"),
    )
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
            library = Path("target/release/libricemath_finite_fields_codes_capi.so").resolve()
            asyncio.run(replay_test(library))
    except ValueError as error:
        parser.exit(1, f"Maven replay: {error}\n")


if __name__ == "__main__":
    main()
