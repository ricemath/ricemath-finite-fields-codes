I’ll inspect the packaging gate commands and their exact offline failure.
I’ll make the smallest allowed change so package and unpacked package checks apply the local number-core patch.
I’ll run focused lint and package checks within the session budget, then report any unrun full-gate work.
Found the review cause: the package creation and extracted-package cargo calls lacked the local patch override; updated those calls to pass the absolute vendor path.
Next I’m checking syntax and running the focused package command with the same override.
The local package build succeeded with the quoted `--config` patch value; the extracted package ran its complete cargo test suite successfully (exit 0). I’m checking the shell syntax and final diff now.
Focused package verification passed; no other gate step was changed. Final state is ready for the factory’s full gate.
- 2026-12-31T13:40:10Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/worker-notes/demand-39f1c8ea5ac64c0db8e3b82cf4eeacc4.md, tools/gate.sh.
Added the required focused gate step for the number unit tests; shell syntax, the focused five tests, and `tools/parts.py --check` pass. The unpacked package suite also exited 0. No full gate run due the session constraint.
