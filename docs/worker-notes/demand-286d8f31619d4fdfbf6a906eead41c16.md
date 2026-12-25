Plan: golangci-lint cache dir failure is env (HOME cache not writable); check tools/gate.sh for how golangci-lint is invoked and set GOLANGCI_LINT_CACHE to a writable dir.
Set GOLANGCI_LINT_CACHE default to tmp in gate.sh line 372
