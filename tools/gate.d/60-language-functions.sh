# Each language has the functions of the C header, or a reason or a gap line; the library exports the header names.
step "Language functions and C library names"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_finite_fields_codes_capi.so
