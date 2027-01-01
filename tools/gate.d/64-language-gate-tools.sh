# Each language gate must fail with its named missing tool before doing other work.
LANGUAGE_GATE_BIN="$PWD/target/language-gate-tools/bin"
mkdir -p "$LANGUAGE_GATE_BIN"
for LANGUAGE_GATE_NAME in bash dirname readlink; do
    ln -sf "$(command -v "$LANGUAGE_GATE_NAME")" "$LANGUAGE_GATE_BIN/$LANGUAGE_GATE_NAME"
done

for LANGUAGE_GATE_PAIR in 'kotlin kotlinc' 'php php' 'swift swift' 'vb dotnet'; do
    read -r LANGUAGE_GATE_SCRIPT LANGUAGE_GATE_TOOL <<< "$LANGUAGE_GATE_PAIR"
    LANGUAGE_GATE_OUTPUT=''
    if LANGUAGE_GATE_OUTPUT=$(PATH="$LANGUAGE_GATE_BIN" bash "$LANGUAGE_GATE_SCRIPT/gate.sh" 2>&1); then
        LANGUAGE_GATE_STATUS=0
    else
        LANGUAGE_GATE_STATUS=$?
    fi
    if [ "$LANGUAGE_GATE_STATUS" -ne 1 ] ||
        ! printf '%s\n' "$LANGUAGE_GATE_OUTPUT" | grep -Fxq "MISSING TOOL: $LANGUAGE_GATE_TOOL"; then
        printf 'Language gate prerequisite failed for %s (status %s):\n%s\n' \
            "$LANGUAGE_GATE_SCRIPT" "$LANGUAGE_GATE_STATUS" "$LANGUAGE_GATE_OUTPUT" >&2
        exit 1
    fi
done

if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
    echo 'Language gate scripts still contain skipped-tool handling' >&2
    exit 1
fi

echo 'Language gate missing-tool checks passed'
