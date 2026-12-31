# Descriptions for assistants: an entry for each Python function, true examples, a word search that finds them.
step "Assistant descriptions and search words (tools/check_assistant.py)"
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so" python3 tools/check_assistant.py pyrmathfinitefieldscodes --self-test
PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_FINITE_FIELDS_CODES_LIB="$PWD/target/release/libricemath_finite_fields_codes_capi.so" python3 tools/check_assistant.py pyrmathfinitefieldscodes
step "Installed wheel: assistant.json equals the documented descriptions"
(
  cd target/wheel-run
  unset RICEMATH_FINITE_FIELDS_CODES_LIB PYTHONPATH
  PYTHONDONTWRITEBYTECODE=1 "$OLDPWD/target/wheel-venv/bin/python" -I -m pytest -q -p no:cacheprovider "$OLDPWD/python/tests/test_assistant.py"
)
