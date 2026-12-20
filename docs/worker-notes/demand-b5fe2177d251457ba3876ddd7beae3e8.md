I will inspect the wheel publish workflow and existing regression tests, then reproduce the reported gate issue.
I will preserve the authorized branch and existing gate checks, and change only what the failure requires.
I will run focused tests and the declared project gate, recording their observed results here.
The publish job already checks out first; running existing prerequisite/Ada tests and the full gate to distinguish an existing failure from the reported timeout.
All 73 prerequisite/Ada regression tests pass. An isolated Node check confirms checkout-first ordering and executes the unchanged tag/version shell block: matching version passes, mismatch fails. Full gate is running.
Gate workflow and lint checks pass; Rust test suites are passing so far. No source change is justified by the current results.
