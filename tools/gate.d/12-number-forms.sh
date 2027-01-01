step "exact number input types"
nice -n 10 cargo test --offline -j 2 --lib number::tests
step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
