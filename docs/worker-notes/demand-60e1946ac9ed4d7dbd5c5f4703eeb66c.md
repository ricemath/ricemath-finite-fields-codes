Implement the Java FFM binding from the repository C header and existing binding patterns.
Add plain Java coverage, replay, error and concurrent-call checks and the Java user page.
Integrate Java checks into the declared gate and run focused checks before the complete gate.
Use only repository sources and preserve the core library, fixtures and plan.
The header has 60 integer calls and three diagnostic/version calls, with no callbacks or floating forms. Java 25 is available. The initial Java test fails because the binding does not exist; implement typed wrappers and shared FFM loading next.
- 2026-12-22T17:27:20Z launcher: no commit for 60 s; 121 s elapsed. Files changed so far: docs/worker-notes/demand-60e1946ac9ed4d7dbd5c5f4703eeb66c.md, java/src/test/java/BindingTest.java.
Added the typed Java API, copied result records, diagnostic exception and FFM loader. The first compile and native round-trip check are running. Next add complete native replay and header coverage, then integrate documentation and gate checks.
The first compile exposed Java 25 restricted-FFM warnings. Added narrow documented suppressions at library loading, downcalls and static C string conversion. Added replay against the existing Rust fixture transport; focused compilation, round-trip, replay and doclint are running.
Added header coverage, complete native replay, error-field checks, four-thread checks and the checked user example. Added Java page and updated shared language links and page checker. Removed unused arenas from metadata-only calls to satisfy javac lint. Java gate integration now requires javac, java and javadoc.
