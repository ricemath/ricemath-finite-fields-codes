I will inspect the existing documentation row and reduce its added lines to the 400-line budget.
I will preserve the checked examples and documentation coverage while simplifying repetition.
I will run the focused Go tests and the declared project gate, keeping edits within the authorized paths.
Preserved all API mappings and example checks; shortened the document setup and validation prose to meet the line budget.
Grouped API mappings with identical units; the row now totals 391 lines including README and this note. Focused tests passed before edits; rerunning from go/ after correcting a root-directory invocation.
The five examples and both document tests pass after the reduction; the full gate has passed Rust tests and is checking the validation report.
The gate stopped at staticcheck because its default cache is read-only; rerunning with writable tool caches under /tmp.
The retry exposed a second read-only Go cache; placing Go, staticcheck and lint caches under /tmp for the final gate run.
Writable caches resolved the gate failures; Go build, vet, formatters and static analysis pass (0 issues). Race tests and cross builds remain.
Finished: reduced the original 475-line row to 387 lines (397 including worker notes); all five examples, both document tests and tools/gate.sh pass, ending GATE GREEN.
