Previously uncaught: 9; killed by this row: 9; equivalent: 0.

The regression test is `every_kind_has_its_exact_exported_name` in
`capi/tests/mutants_1_error_kind.rs`. It calls both exported helpers for all ten
documented kinds, with and without position bits, including signed codes. It
also checks unrecognized low-byte values against `unknown`.

| Location in `capi/src/lib.rs` | Mutation | Checkable reason the test kills it |
|---|---|---|
| `rm_finitefieldscodes_error_kind_name`, 397:9 | Delete match arm 0 | Kind 0 must return `ok`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 398:9 | Delete match arm 1 | Kind 1 must return `invalid_input`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 399:9 | Delete match arm 2 | Kind 2 must return `buffer_too_small`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 400:9 | Delete match arm 3 | Kind 3 must return `no_inverse`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 401:9 | Delete match arm 4 | Kind 4 must return `no_value`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 402:9 | Delete match arm 5 | Kind 5 must return `overflow`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 403:9 | Delete match arm 6 | Kind 6 must return `decoding_failure`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 405:9 | Delete match arm 8 | Kind 8 must return `panic`, but deleting its arm returns `unknown`. |
| `rm_finitefieldscodes_error_kind_name`, 406:9 | Delete match arm 9 | Kind 9 must return `unknown_error`, but deleting its arm returns `unknown`. |

There are no equivalent mutants among these nine.

The timeout mutation is `text`, 139:11, deleting `!` from
`while !src.is_char_boundary(end)`. The original loop decreases `end` until it
reaches a UTF-8 boundary, at latest zero, so it has a finite bound. The changed
loop has no bound that stops it: an ASCII prefix reaches zero, zero is always a
character boundary, and `saturating_sub(1)` leaves zero unchanged forever. The
mutation also skips boundary repair when the initial index splits a character.
Production code is unchanged; this mutation requires the mutation runner's
timeout rather than a test that waits for the loop to finish.

The remaining integration tests check positioned return codes and detail codes,
presence bits, zeroed unused fields, null output precedence, optional detail,
exact output capacity against the core result, and complete detail clearing on
success. Diagnostic text tests check empty text, exact lengths 31 and 127,
overlong text, UTF-8 cuts, zero padding, and final nul bytes in the fixed arrays.

Validation used cargo-mutants 27.1.0, offline, for package
`ricemath-finite-fields-codes-capi` and file `capi/src/lib.rs`, with
`--no-shuffle -j 2 -o target/mutants-capi-1` (two workers follow the repository
CPU limit). The baseline tested 57 mutants: 9 missed, 42 caught, 5 unviable,
and 1 timeout. The rerun with these tests and `-v` tested the same 57: no
missed mutants, 51 caught, 5 unviable, and the same text-loop timeout. All nine
listed name-arm deletions were explicitly reported caught. The runner exits
3 because of that timeout, which is not an equivalent mutant.

The five new tests passed together in 0.05 seconds in the focused run and
0.00 seconds in the workspace run. The complete offline workspace test run
and focused clippy check passed.

The full gate exited 0 with final line `GATE GREEN`, using
`XDG_CACHE_HOME="$PWD/target/cache" nice -n 10 tools/gate.sh` so staticcheck
could write its cache inside the checkout. The first gate attempt stopped
because the default staticcheck cache directory was read-only.
