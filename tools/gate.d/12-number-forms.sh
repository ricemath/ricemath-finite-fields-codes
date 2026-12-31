step "exact number input types"
nice -n 10 cargo test --offline -j 2 --lib number::tests
