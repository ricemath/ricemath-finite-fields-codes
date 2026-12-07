# Worker notes: FFCODES-MUTANTS-7-BCH-FIELD-SQFREE-FACTOR
Plan: read AGENTS.md, inspect the MISSED mutant sites in src/bch.rs, field.rs, sqfree.rs, factor.rs.
Write tests in tests/mutants_7_bch_field.rs (public API) that kill them; document equivalents and TIMEOUT loop limits in docs/mutants/7-bch-field.md.
Tests only; no src change outside #[cfg(test)]. Run gate at the end.
