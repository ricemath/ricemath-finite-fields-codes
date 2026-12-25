"""Generate MATLAB wrappers and the MEX dispatch table from the C header."""

import argparse
import difflib
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
PREFIX = "rm_finitefieldscodes_"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"
TYPES = {
    "uint32_t": "mxUINT32_CLASS",
    "uint64_t": "mxUINT64_CLASS",
    "int64_t": "mxINT64_CLASS",
    "int32_t": "mxINT32_CLASS",
    "size_t": "mxUINT64_CLASS",
    "uint16_t": "mxUINT16_CLASS",
    "uint8_t": "mxUINT8_CLASS",
}
SYMBOL_KINDS = ("uint16_t", "uint8_t")


def slice_binding(
    name: str, params: list[list[str]], structs: dict[str, list[tuple[str, str]]]
) -> tuple[list[str], list[str]]:
    """Bind pointer/length inputs and bounded caller-owned C output buffers."""
    lines = [
        (
            f"static mxArray *call_{name}(const mxArray **args, "
            "RmFinitefieldscodesErrorDetail *detail) {"
        ),
    ]
    inputs, actual, outputs = [], [], []
    index = 0
    while index < len(params) - 1:
        kind, key = params[index]
        key = key.lstrip("*")
        if kind.startswith("const "):
            kind = kind.removeprefix("const ")
            lines.extend(
                [
                    f"    const size_t {key}_len = (size_t)element_count(args[{len(inputs)}]);",
                    f"    {kind} *{key} = mxCalloc({key}_len + 1, sizeof(*{key}));",
                    f"    for (size_t i = 0; i < {key}_len; ++i) {{",
                    (
                        f"        {key}[i] = ({kind})input_integer(args[{len(inputs)}], i, "
                        f"{limit(kind)}, {int(kind == 'int32_t')});"
                    ),
                    "    }",
                ]
            )
            inputs.append(key)
            actual.extend([key, f"{key}_len"])
            index += 2
            continue
        if "*" not in params[index][1]:
            lines.append(f"    check_scalar(args[{len(inputs)}]);")
            lines.append(
                f"    const {kind} {key} = ({kind})input_integer(args[{len(inputs)}], "
                f"0, {limit(kind)}, 0);"
            )
            inputs.append(key)
            actual.append(key)
        else:
            buffered = index + 1 < len(params) and params[index + 1][1] == key + "_cap"
            outputs.append((kind, key, buffered))
            # C API degree limits: products need 129 coefficients, other outputs at most 65.
            capacity = 129 if name == "poly_mul" else 65
            if kind in SYMBOL_KINDS and buffered:
                # Symbol buffers: 2^16 entries; the decoder scratch needs 8(n-k+1) entries.
                capacity = 524296 if key == "scratch" else 65536
                lines.extend(
                    (
                        f"    static {kind} {key}[{capacity}];",
                        f"    memset({key}, 0, sizeof({key}));",
                    )
                )
            elif kind.endswith("Factor"):
                lines.append(f"    {kind} *{key} = mxCalloc({capacity}, sizeof(*{key}));")
            else:
                lines.append(
                    f"    {kind} {key}" + (f"[{capacity}] = {{0}};" if buffered else " = {0};")
                )
            actual.append(key if buffered else "&" + key)
            if buffered:
                actual.append(str(capacity))
                index += 1
        index += 1
    if "uint64_t" in (kind for kind, _ in params):
        lines = [
            re.sub(
                r"\(uint64_t\)input_integer\((args\[\d+\]), (i|0), [^,]+, [01]\)",
                r"input_word(\1, \2)",
                line,
            )
            for line in lines
        ]
    lines.append(f"    const int32_t status = {PREFIX}{name}({', '.join(actual)}, detail);")
    for kind, key in params[:-1]:
        if kind.startswith("const "):
            lines.append(f"    mxFree({key.lstrip('*')});")
    lines.append("    if (status != 0) {")
    lines.extend(f"        mxFree({key});" for kind, key, _ in outputs if kind.endswith("Factor"))
    lines.extend(["        return mxCreateDoubleMatrix(0, 0, mxREAL);", "    }"])
    lines.extend(slice_output(name, outputs, structs))
    return inputs, lines


def slice_output(
    name: str, outputs: list[tuple[str, str, bool]], structs: dict[str, list[tuple[str, str]]]
) -> list[str]:
    """Convert C output scalars, buffers and records to exact MATLAB values."""
    lines: list[str] = []
    values = []
    known = {
        "rs_encode": "n",
        "rs_syndromes": "n - k",
        "rs_decode": "n",
        "rs_decode_erasures": "n",
        "weight_distribution": "n + 1",
        "macwilliams": "n + 1",
        "bch_syndromes": "(size_t)t * 2",
        "gf2m_fill_tables": "((size_t)1 << m)",
        "rs2m_encode": "n",
        "rs2m_encode_bytes": "n",
        "rs2m_syndromes": "n - k",
        "rs2m_syndromes_bytes": "n - k",
        "rs2m_decode": "n",
        "rs2m_decode_bytes": "n",
    }
    for kind, key, buffered in outputs:
        if key.endswith("_len") or key == "scratch":
            continue
        if buffered:
            count = key + "_len" if any(k == key + "_len" for _, k, _ in outputs) else known[name]
            value = (
                f"factors({key}, {count})"
                if kind.endswith("Factor")
                else f"column({key}, {count}, {TYPES[kind]}, sizeof(*{key}))"
            )
        elif kind in structs:
            for field_kind, field in structs[kind]:
                values.append((field, f"scalar(&{key}.{field}, {TYPES[field_kind]})"))
            continue
        else:
            value = f"scalar(&{key}, {TYPES[kind]})"
        values.append((key.removeprefix("out_") if key != "out" else key, value))
    if len(values) == 1:
        lines.append(f"    return {values[0][1]};")
    else:
        labels = ", ".join(f'"{key}"' for key, _ in values)
        lines.extend(
            [
                f"    const char *fields[] = {{{labels}}};",
                f"    mxArray *result = mxCreateStructMatrix(1, 1, {len(values)}, fields);",
            ]
        )
        for i, (_, value) in enumerate(values):
            lines.append(f"    mxSetFieldByNumber(result, 0, {i}, {value});")
        lines.append("    return result;")
    lines.append("}")
    return lines


def limit(kind: str) -> str:
    """Exclusive upper bound for each supported integer input."""
    return {
        "uint32_t": "4294967296.0",
        "int32_t": "2147483648.0",
        "uint16_t": "65536.0",
        "uint8_t": "256.0",
        "uint64_t": "18446744073709551616.0",
        "size_t": "((double)SIZE_MAX + 1.0)",
    }[kind]


def generate() -> tuple[dict[str, str], list[str]]:
    """Return all generated text and the explicitly skipped function names."""
    header = (ROOT / "capi/include/ricemath_finitefieldscodes.h").read_text()
    structs = {
        name: re.findall(r"(\w+) (\w+);", body)
        for name, body in re.findall(r"typedef struct (\w+) \{(.*?)\}", header, re.DOTALL)
    }
    files = {"miss_hit.cfg": "enable: false\n"}
    table, entries, skipped = [], [], []
    pattern = rf"int32_t {PREFIX}(\w+)\((.*?)\); /\* (.*?) \*/"
    for name, declaration, help_text in re.findall(pattern, header):
        if name == "error_kind":
            continue
        params = [part.strip().rsplit(" ", 1) for part in declaration.split(",")]
        if (
            params[-1][1] != "*detail"
            or params[-2][1] != "*out"
            or any("*" in kind + key for kind, key in params[:-2])
        ):
            inputs, lines = slice_binding(name, params, structs)
            args = ", ".join(inputs)
            files[f"+ricemath/+finitefieldscodes/{name}.m"] = (
                f"function [result, err] = {name}({args})\n% {name.upper()} {help_text}\n"
                "% Inputs: real integer vectors for slices and scalars for other arguments.\n"
                "% Outputs: columns; division q/r, decode out/errors, degree out/found;\n"
                "% factors have multiplicity, len and trimmed coeffs fields.\n"
                "% Errors: ricemath:finitefieldscodes:<C kind name>.\n"
                + COPYRIGHT
                + "    [result, err] = ricemath_finitefieldscodes_call(nargout, "
                + f"'{name}', '__slices__', "
                + f"{args});\nend\n"
            )
            table.extend(lines)
            entries.append(f'    {{"{name}", {len(inputs)}, 1, call_{name}}},')
            continue
        inputs, output = params[:-2], params[-2][0]
        if any(kind not in TYPES for kind, _ in inputs):
            skipped.append(name)
            continue
        fields = structs.get(output, [])
        args = ", ".join(key for _, key in inputs)
        files[f"+ricemath/+finitefieldscodes/{name}.m"] = (
            f"function [result, err] = {name}({args})\n% {name.upper()} {help_text}\n"
            f"% Usage: result = ricemath.finitefieldscodes.{name}({args});\n"
            f"% Inputs: {args}; real integer arrays, counts or bit masks (dimensionless).\n"
            "% Outputs: exact integer arrays; structs retain C field names.\n"
            "% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.\n"
            + COPYRIGHT
            + "    [result, err] = ricemath_finitefieldscodes_call(nargout, "
            + f"'{name}', {args});\nend\n"
        )
        table.extend(
            (
                (
                    f"static mxArray *call_{name}(const mxArray **args, "
                    "RmFinitefieldscodesErrorDetail *detail) {"
                ),
                "    const mwSize count = element_count(args[0]);",
            )
        )
        dims = "mxGetNumberOfDimensions(args[0]), mxGetDimensions(args[0])"
        if fields:
            labels = ", ".join(f'"{key}"' for _, key in fields)
            table.extend(
                [
                    f"    const char *fields[] = {{{labels}}};",
                    f"    mxArray *result = mxCreateStructArray({dims}, {len(fields)}, fields);",
                ]
            )
        else:
            table.append(
                f"    mxArray *result = mxCreateNumericArray({dims}, {TYPES[output]}, mxREAL);"
            )
        table.extend(
            [
                "    for (mwIndex index = 0; index < count; ++index) {",
                f"        {output} out;",
            ]
        )
        for index, (kind, key) in enumerate(inputs):
            limit = {
                "uint32_t": "4294967296.0",
                "uint16_t": "65536.0",
                "uint64_t": "18446744073709551616.0",
                "size_t": "((double)SIZE_MAX + 1.0)",
            }[kind]
            table.append(
                f"        const {kind} {key} = input_word(args[{index}], (size_t)index);"
                if kind == "uint64_t"
                else (
                    f"        const {kind} {key} = ({kind})input_integer(args[{index}], "
                    f"(size_t)index, {limit}, 0);"
                )
            )
        table.extend(
            [
                f"        if ({PREFIX}{name}({args}, &out, detail) != 0) {{",
                "            mxDestroyArray(result);",
                "            return mxCreateDoubleMatrix(0, 0, mxREAL);",
                "        }",
            ]
        )
        for field_index, (kind, key) in enumerate(fields):
            table.append(
                f"        mxSetFieldByNumber(result, index, {field_index}, "
                f"scalar(&out.{key}, {TYPES[kind]}));"
            )
        if not fields:
            table.append(
                "        memcpy((char *)mxGetData(result) + (size_t)index * sizeof(out),"
                " &out, sizeof(out));"
            )
        table.extend(["    }", "    return result;", "}"])
        entries.append(f'    {{"{name}", {len(inputs)}, 0, call_{name}}},')
    table.extend(["static const Entry entries[] = {", *entries, "};", ""])
    files["ricemath_finitefieldscodes_mex_table.h"] = "\n".join(table)
    files["+ricemath/+finitefieldscodes/version.m"] = (
        "function [result, err] = version()\n% VERSION Return the C library package version.\n"
        "% Usage: result = ricemath.finitefieldscodes.version(); no inputs or errors.\n"
        + COPYRIGHT
        + "    [result, err] = ricemath_finitefieldscodes_call(nargout, 'version');\nend\n"
    )
    return files, skipped


def main() -> int:
    """Write generated files, check drift, or list the binding coverage."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    args = parser.parse_args()
    files, skipped = generate()
    if args.list or args.list_skipped:
        names = skipped if args.list_skipped else [Path(p).stem for p in files if p.endswith(".m")]
        if names:
            print("\n".join(sorted(names)))
        return 0
    existing = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()}
    failed = False
    for name in sorted(existing | files.keys()):
        path = DEST / name
        actual = path.read_text() if path.exists() else ""
        expected = files.get(name, "")
        if args.check:
            if actual != expected or name not in files:
                print(
                    "".join(
                        difflib.unified_diff(
                            actual.splitlines(keepends=True),
                            expected.splitlines(keepends=True),
                            fromfile=str(path),
                            tofile=f"generated/{name}",
                        )
                    )
                )
                failed = True
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(expected)
        else:
            path.unlink()
    return int(failed)


if __name__ == "__main__":
    raise SystemExit(main())
