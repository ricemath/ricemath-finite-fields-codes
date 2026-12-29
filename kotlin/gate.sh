#!/usr/bin/env bash
set -euo pipefail
cd -- "${BASH_SOURCE[0]%/*}/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
trap 'exit 1' ERR
for tool in javac java; do
    command -v "$tool" >/dev/null 2>&1 || { echo "Kotlin: required tool $tool is absent" >&2; exit 1; }
done
KOTLIN_COMPILER=$(readlink -f "$(command -v kotlinc)")
KOTLIN_STDLIB="${KOTLIN_COMPILER%/*}/../lib/kotlin-stdlib.jar"
[[ -f "$KOTLIN_STDLIB" ]] || { echo "Kotlin: kotlin-stdlib.jar is absent beside the compiler" >&2; exit 1; }
mkdir -p target/kotlin/java target/kotlin/classes target/kotlin/example
python3 -I kotlin/generate.py --check
nice -n 10 cargo build --release --offline --locked -j 2 -p ricemath-finite-fields-codes-capi
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results -- --before 57 > target/kotlin/fixture_results.tsv
javac --release 22 -Xlint:all -Werror -parameters -d target/kotlin/java java/src/main/java/com/ricemath/finitefieldscodes/*.java
kotlinc -Werror -java-parameters -jvm-target 22 -classpath target/kotlin/java \
    kotlin/src/main/kotlin/com/ricemath/finitefieldscodes/kotlin/*.kt kotlin/src/test/kotlin/TestMain.kt -d target/kotlin/classes
KOTLIN_CP="target/kotlin/classes:target/kotlin/java:$KOTLIN_STDLIB"
KOTLIN_RUN=(java --enable-native-access=ALL-UNNAMED "-Dricemath.finite-fields-codes.lib=$PWD/target/release/libricemath_finite_fields_codes_capi.so" -cp "$KOTLIN_CP")
for test in coverage replay errors page; do
    "${KOTLIN_RUN[@]}" TestMainKt "$test"
done
kotlinc -Werror -jvm-target 22 -classpath "$KOTLIN_CP" target/kotlin/Example.kt -d target/kotlin/example
java --enable-native-access=ALL-UNNAMED "-Dricemath.finite-fields-codes.lib=$PWD/target/release/libricemath_finite_fields_codes_capi.so" \
    -cp "target/kotlin/example:$KOTLIN_CP" ExampleKt > target/kotlin/example-actual.txt
cmp target/kotlin/example-expected.txt target/kotlin/example-actual.txt
echo 'Kotlin: page example passed'
echo 'Kotlin GATE GREEN'
