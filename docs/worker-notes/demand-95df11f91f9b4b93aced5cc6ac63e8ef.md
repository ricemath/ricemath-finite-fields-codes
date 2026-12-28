Inspect the PHP package and task requirements against the current base.
Complete missing wrapper, generator, tests and user page within the allowed paths.
Run the PHP gate, page checker and lint checker; leave the full gate to the factory.
Coverage test fails as expected because the PHP adapter does not exist yet; implement the shared adapter next.
- 2026-12-28T17:10:54Z launcher: no commit for 60 s; 278 s elapsed. Files changed so far: docs/worker-notes/demand-95df11f91f9b4b93aced5cc6ac63e8ef.md, php/composer.json, php/not-in-this-package.tsv, php/src/FiniteFieldsCodes.php, php/src/FiniteFieldsCodesException.php, php/src/Kind.php, php/src/Result.php, php/src/declarations.h, php/tests/coverage.php, tools/gen_php.py.
Implemented the FFI adapter, generated declarations and exact-bit replay tests; preparing loader, error and page checks.
- 2026-12-28T17:12:26Z launcher: no commit for 61 s; 370 s elapsed. Files changed so far: docs/worker-notes/demand-95df11f91f9b4b93aced5cc6ac63e8ef.md, php/composer.json, php/gate.sh, php/not-in-this-package.tsv, php/src/FiniteFieldsCodes.php, php/src/FiniteFieldsCodesException.php, php/src/Kind.php, php/src/Result.php, php/src/declarations.h, php/tests/bootstrap.php, php/tests/coverage.php, php/tests/replay.php.
The standalone PHP gate is running; page and lint validation will identify any remaining compatibility or documentation gaps.
Page checker and lint baseline checker pass. The first PHP gate found a test expectation using the enum spelling instead of the C kind-name spelling; corrected that expectation.
Corrected CData diagnostic extraction to read scalar fields directly; checking full replay output next.
Error and loader tests now pass. Applied the same direct-scalar extraction to output lengths after replay exposed the PHP FFI null-coalescing behavior.
Repeated loader tests now use random target directories; independent replay suites are running to expose any remaining adapter shape mismatches.
GF2m replay passes all 1631 rows and NTT replay passes all 213 rows. Updated native replay encoding for unsigned count arrays and made the complete example safe to load once.
Final verification: the PHP gate passes all replay suites, errors, loader and page example. Added a page-table check against current C declarations so newly added calls cannot be omitted from the user page.
Completed: standalone PHP gate, page checker, generator check and ruff/lint checks pass. Coverage also executes an injected missing-function probe and confirms exit 1 with the function name. Full repository gate is reserved for the factory as instructed.
