Add focused tests for the listed Hamming, polynomial, Reed–Muller and Reed–Solomon mutants.
Keep production code and generated fixtures unchanged.
Check mutations individually when cargo-mutants is unavailable, document equivalents and loop limits, then run the project gate.
cargo-mutants is installed; the six-file sweep contains 636 mutants. Added boundary tests while its baseline runs; checking which reported survivors are equivalent.
