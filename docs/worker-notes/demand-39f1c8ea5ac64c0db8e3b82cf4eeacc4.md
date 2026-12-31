I’ll inspect the packaging gate commands and their exact offline failure.
I’ll make the smallest allowed change so package and unpacked package checks apply the local number-core patch.
I’ll run focused lint and package checks within the session budget, then report any unrun full-gate work.
Found the review cause: the package creation and extracted-package cargo calls lacked the local patch override; updated those calls to pass the absolute vendor path.
Next I’m checking syntax and running the focused package command with the same override.
