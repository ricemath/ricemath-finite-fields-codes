Implement the Perl Reed–Muller and Reed–Solomon ports from the repository's Rust mathematics and Perl conventions.
Write fixture replay and edge tests first, preserving exact values and error classes.
Limit implementation changes to the named Perl files; record progress here as required by the launcher.
Run focused Perl tests and the configured tools/gate.sh before handoff.
Read the Rust algorithms and earlier Perl ports; outputs are exact, and supplemental rows cover first-order decoding and erasures. Next write replay and boundary tests before implementation.
The new replay test fails on the base because the APIs are absent. Wrote Reed-Muller majority/Hadamard decoding and exact prime-field encoding; next implement Berlekamp-Massey with erasures.
