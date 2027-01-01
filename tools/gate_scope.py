"""Leave out the gate steps of the languages that a change does not touch.

This is for a review (SKYBUILD_REVIEW_BASE names the base commit), not for the merge gate.
Usage: python3 -I tools/gate_scope.py OUT          write the shorter gate to OUT
       python3 -I tools/gate_scope.py --self-test  check the rules against tools/gate.sh

The rules come from the model in docs/sources/gate-scope-model/gate_scope.py (MIT, see
PROVENANCE.md). This file loads the model and reuses its functions; it adds the rules of this
library: the scoped parts of tools/gate.d/ and the self-test. Exit code 3 means that the whole
gate must run: a changed file is not known, or git or the shell reports an error.
"""

import importlib.util
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
GATE = ROOT / "tools/gate.sh"
MODEL = ROOT / "docs/sources/gate-scope-model/gate_scope.py"


def _load() -> Any:  # noqa: ANN401 - the model is a loaded module with no static type
    """Load the model with the root of this repository."""
    spec = importlib.util.spec_from_file_location("gate_scope_model", MODEL)
    if spec is None or spec.loader is None:
        message = f"cannot load {MODEL}"
        raise ImportError(message)
    module: Any = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.ROOT, module.GATE = ROOT, GATE
    return module


_m = _load()
LANGUAGES, RUST, WHOLE = _m.LANGUAGES, _m.RUST, _m.WHOLE
owner, part_owner, kept, language = _m.owner, _m.part_owner, _m.kept, _m.language
sections, shorten, valid = _m.sections, _m.shorten, _m.valid
step_language, test_steps, main = _m.step_language, _m.test_steps, _m.main

_LOOP = re.compile(
    r"^for part in tools/gate\.d/\[0-9\]\[0-9\]-\*\.sh; do\n.*?^done$",
    re.MULTILINE | re.DOTALL,
)


def scoped_gate(text: str, langs: set[str]) -> tuple[str, list[str]]:
    """Scope the main gate and each sourced part without changing the merge gate."""
    short, left_out = shorten(text, langs)
    if not _LOOP.search(short):
        message = "gate part loop is not recognized"
        raise ValueError(message)
    shortened = [
        shorten(path.read_text(), langs)
        for path in sorted((ROOT / "tools/gate.d").glob("[0-9][0-9]-*.sh"))
    ]
    left_out += [title for _, skipped in shortened for title in skipped]
    joined = "".join(f"(\n:\n{body}\n)\n" for body, _ in shortened)
    return _LOOP.sub(lambda _: joined, short), left_out


def self_test() -> int:
    """Check the rules for each language on the gate of this library."""
    text = GATE.read_text()
    errors = [
        f"{files}: wrong languages"
        for files, want in (
            (["perl/a.pm", "src/lib.rs"], None),
            (["CHANGELOG.md"], set()),
            ([], None),
            (["perl/a.pm", "CHANGELOG.md"], {"perl"}),
            (["perl/a.pm", "r/b.R"], {"perl", "r"}),
            (["tests/gate_scope.rs"], {RUST}),
            (["tests/fixtures/example.csv"], {RUST}),
            (["tests/gate_scope.rs", "perl/a.pm"], {RUST, "perl"}),
            (["src/si.rs"], None),
            (["capi/src/lib.rs"], None),
            (["unknown.file"], None),
            (["perl/a.pm", "unknown.file"], None),
            (["README.md", "AGENTS.md", "docs/guide.md"], set()),
            (["docs/perl.md"], {"perl"}),
            (["docs/python-release.md"], {"python"}),
            (["tools/gen_perl.py"], {"perl"}),
            (["tools/gen_python_forms.py"], {"python"}),
            (["tools/wasm-replay/smoke.mjs"], {"wasm", "excel", "sheets", "xll"}),
            (["docs/excel-xll.md"], {"xll", "excel", "wasm"}),
            (["tools/gen_excel_xll.py"], {"xll", "excel", "wasm"}),
            (["tools/language_gaps/perl.txt"], {"perl"}),
            (["tools/lint/perl.toml"], {"perl"}),
            (["tools/lint/baseline.d/perl-forms.txt"], {"perl"}),
            (["tools/lint/ruff.toml"], None),
            (["tools/gate.d/96-plain-words.sh"], None),
            (["tools/gate.d/99-missing.sh"], None),
            (["tools/gate.sh"], None),
            (["tools/exact_scope.txt"], None),
            (["tools/gen_capi.py"], None),
            (["excel/src/functions.ts"], {"excel", "wasm", "xll"}),
            (["kotlin/src/test.kt"], {"kotlin", "java"}),
            (["vb/test.vb"], {"vb", "csharp"}),
        )
        if kept(files) != want
    ]
    for body, want in (
        ('step "Go: test"\ntrue\n', "go"),
        ('step "Go: build"\ntrue\nstep "Go: test"\ntrue\n', "go"),
        ('step "unnamed check"\ntrue\n', None),
        ('step "Go: test"\ntrue\nstep "Python: test"\ntrue\n', None),
        ("# no step title\ntrue\n", None),
    ):
        if part_owner(body) != want:
            errors.append(f"gate part {body!r}: wrong owner")
    for lang in LANGUAGES:
        selected = kept([LANGUAGES[lang][1][0] + "file"]) or set()
        short, left_out = scoped_gate(text, selected)
        # A step that sets a name or folder for a kept step stays, so a retained step is no error.
        if not left_out:
            errors.append(f"{lang}: no step is left out")
        if not valid(short):
            errors.append(f"{lang}: the shell cannot read the shorter gate")
        if any(language(title) == lang for title in left_out):
            errors.append(f"{lang}: its own step is left out")
        if "GATE GREEN (SCOPED)" not in short:
            errors.append(f"{lang}: it does not print GATE GREEN (SCOPED)")
    errors.extend(test_steps(text))
    print("\n".join(errors) or "gate_scope self-test: ok")
    return 1 if errors else 0


# The model calls these names in its own namespace; give it the versions of this library.
_m.scoped_gate, _m.self_test = scoped_gate, self_test

if __name__ == "__main__":
    sys.exit(main())
