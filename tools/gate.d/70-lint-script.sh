# One lint script for the languages other than Rust and Python (perl, matlab, ada, go, java, ...).
step "Lint script for each language (tools/lint.sh --all)"
sh tools/lint.sh --all
