Implement the Go fixture replay helpers, shared types, and prime field API within the five assigned Go files.
Read the plan and permitted local sources, then write failing Go tests before implementation.
Preserve exact fixture comparisons and Rust validation order; use no dependencies.
Run focused tests, verify a deliberately changed IsPrime result fails replay, then run tools/gate.sh.
Wrote the requested tests first, then implemented shared types and field arithmetic; next implement exact fixture replay and check compilation failures and formatting.
Base tests failed compilation as expected; exact replay and the Go implementation are written. First race test is compiling; reducing duplication to respect the line budget before gate validation.
