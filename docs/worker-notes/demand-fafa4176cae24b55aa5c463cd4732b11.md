Plan: rebuild docs/c-api.md as a user page with a section per function; a /tmp generator runs each C example against the release lib.
Add capi/tests/c_page_examples.rs: extract each c block and its text block, compile, run, compare.
Keep old build, error, struct and example text; move maintainer text to Technical notes.
