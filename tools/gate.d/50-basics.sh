# Small rules of the repository, the parts list and the pkg-config file of the C library.
step "Repository basics"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "Parts list and pkg-config file of the C library"
BASICS_TMP=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-finite-fields-codes-capi "$BASICS_TMP/sbom.cdx.json"
grep -q '"bomFormat": "CycloneDX"' "$BASICS_TMP/sbom.cdx.json"
mkdir -p "$BASICS_TMP/pkg/include" "$BASICS_TMP/pkg/lib"
cp capi/include/*.h "$BASICS_TMP/pkg/include/"
cp target/release/libricemath_finite_fields_codes_capi.so "$BASICS_TMP/pkg/lib/"
python3 -I tools/c_pkg_config.py "$BASICS_TMP/pkg" ricemath_finite_fields_codes_capi
export PKG_CONFIG_PATH="$BASICS_TMP/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/tests/smoke.c \
    $(pkg-config --cflags --libs ricemath_finite_fields_codes_capi) \
    -Wl,-rpath,"$BASICS_TMP/pkg/lib" -o "$BASICS_TMP/smoke"
"$BASICS_TMP/smoke" >/dev/null
unset PKG_CONFIG_PATH
