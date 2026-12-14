Plan: rebuild docs/c-api.md as a user page with a section per function; a /tmp generator runs each C example against the release lib.
Add capi/tests/c_page_examples.rs: extract each c block and its text block, compile, run, compare.
Keep old build, error, struct and example text; move maintainer text to Technical notes.
- 2026-12-14T09:19:00Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-fafa4176cae24b55aa5c463cd4732b11.md.
Examples all run (/tmp/g/ex.py, run.py). Next: build.py page builder, then test file.
- 2026-12-14T09:21:00Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/worker-notes/demand-fafa4176cae24b55aa5c463cd4732b11.md.
