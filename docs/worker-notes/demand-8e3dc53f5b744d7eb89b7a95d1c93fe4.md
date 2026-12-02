Review the existing minimal-polynomial and order changes against the reported function budget.
Reuse approved oracle helpers where it preserves independent validation routes.
Keep the fix within the assigned files and run focused tests plus the project gate.
Focused tests passed before the fix; consolidated input checks into replay_and_properties, preserving all assertions and reducing added functions from nine to eight.
The merged test exceeded the lint line limit; removed two checks already covered by generated rows and reused common::error_text for the retained validation-order assertion.
Confirmed eight added functions; lint and the consolidated 127-row test pass. Full gate is running standard and no_std suites.
Completed: function count is eight; all 127 fixture rows and properties pass, and tools/gate.sh finished with GATE GREEN including no_std and microcontroller checks.
