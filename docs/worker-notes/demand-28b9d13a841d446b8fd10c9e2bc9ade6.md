Fixed ruff findings in .scratch/rpkg_gen.py and cobol/tools/gen_cases.py (string output unchanged).
Added a prototype in fortran/test/reference.c for -Wmissing-prototypes.
Go rangeValCopy: four loops in .gen528/run/main.go now index (path in the task says .gen528/tree/..., real path is .gen528/run).
No baseline entries for these files in tools/lint/baseline.txt or ruff-baseline.toml, so nothing to lower.
Next: run gcc, gofmt/go vet, check_lints, generator tests.
