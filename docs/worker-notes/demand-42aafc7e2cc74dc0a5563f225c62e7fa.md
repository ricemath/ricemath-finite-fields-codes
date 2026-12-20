Read PLAN.md, AGENTS.md and the workflow before changing anything.
The publish job currently downloads artifacts before checking out the repository.
Add the requested pinned checkout as its first step, leaving the other steps intact.
Verify the step order and uniqueness, then run the declared project gate.
This required session note is the only planned file outside the workflow.
