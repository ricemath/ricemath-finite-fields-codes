This attempt addresses the post-check finding that the Perl part 4 patch exceeds 400 lines.
Read the repository plan and rules, inspect the existing patch, and reduce duplication.
Preserve the seven function ports, exact errors, fixture replay, and edge coverage.
Run focused Perl tests and the declared project gate before handing off.
Baseline focused replay passes: 1,079 fixture rows, 1,562 assertions; reducing extension-field duplication next.
Extension arithmetic now delegates to the existing public polynomial operations; replay remains the validation target. Perltidy requires its installed library path.
Shared Gaussian reduction now serves both norm and minimal polynomial; redundant sphere-volume overflow checks are covered by the positive running sum. Running replay after these changes.
The full gate reached Go staticcheck and failed because its cache is outside writable roots; rerun with tool caches in /tmp. Focused replay still passes after shared reduction.
All Perl tests pass (3,719 assertions, 19 seconds). Eliminating duplicate helper work and irrelevant fixture-file reads while keeping the asserted 1,079-row total.
Gate rerun now passes Go staticcheck with /tmp caches; all Perl lint checks and the complete Perl suite have passed.
