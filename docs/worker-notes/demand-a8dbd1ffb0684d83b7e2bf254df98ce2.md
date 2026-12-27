I will inspect the named package pages and docs for registry version claims.
I will remove only unnecessary package release versions and registry dates, preserving required language or command versions.
I will add a focused checker and wire it into the gate without weakening existing checks.
I will run only focused checks for changed files, since the full gate exceeds the session budget.
The existing version checker already covers pip/npm commands; the gate runs its main and self-test modes. I found stale registry-version statements in the docs beyond command lines, while release history pages need separate review against the task allowance.
- 2026-12-27T02:44:41Z launcher: no commit for 60 s; 122 s elapsed. Files changed so far: README.md, docs/worker-notes/demand-a8dbd1ffb0684d83b7e2bf254df98ce2.md, go/README.md, tools/check_versions.py, wasm/js/README.md.
Removed stale release number and date claims from the package landing pages, including Go, Perl, Python, JavaScript, MATLAB, Excel, and the root README; kept CHANGELOG history and current install commands. Next I will run focused version, lint, page checks, and diff validation.
Focused checks passed: `python3 -I tools/check_versions.py`, its `--self-test` (7 cases), Ruff on the changed checker, and `git diff <base> --check`. The Markdown scan found no stale registry release-version/date phrases; the full gate was intentionally not run due its 20–24 minute duration and the session instruction.
Final: source and documentation edits are complete; the launcher handles snapshot/commit. No full-gate result is claimed.
