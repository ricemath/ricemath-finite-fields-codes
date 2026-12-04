"""Generate scalar MATLAB wrappers and the MEX dispatch table from the C header."""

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
    "size_t": "mxUINT64_CLASS",
}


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
            skipped.append(name)
            continue
        inputs, output = params[:-2], params[-2][0]
        if any(kind not in TYPES for kind, _ in inputs):
            skipped.append(name)
            continue
        fields = structs.get(output, [])
        args = ", ".join(key for _, key in inputs)
        files[f"+ricemath/+finitefieldscodes/{name}.m"] = (
            f"function result = {name}({args})\n% {name.upper()} {help_text}\n"
            f"% Usage: result = ricemath.finitefieldscodes.{name}({args});\n"
            f"% Inputs: {args}; real integer arrays, counts or bit masks (dimensionless).\n"
            "% Outputs: exact integer arrays; structs retain C field names.\n"
            "% Errors: ricemath:finitefieldscodes:<C kind name>; see C API checks.\n"
            + COPYRIGHT
            + f"    result = ricemath_finitefieldscodes_call('{name}', {args});\nend\n"
        )
        table.extend(
            (
                f"static mxArray *call_{name}(const mxArray **args) {{",
                "    const mwSize count = mxGetNumberOfElements(args[0]);",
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
                "        RmFinitefieldscodesErrorDetail detail = {0};",
            ]
        )
        for index, (kind, key) in enumerate(inputs):
            limit = {
                "uint32_t": "4294967296.0",
                "uint64_t": "18446744073709551616.0",
                "size_t": "((double)SIZE_MAX + 1.0)",
            }[kind]
            table.append(
                f"        const {kind} {key} = ({kind})integer(args[{index}], index, {limit});"
            )
        table.append(f"        check({PREFIX}{name}({args}, &out, &detail), &detail);")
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
        entries.append(f'    {{"{name}", {len(inputs)}, call_{name}}},')
    table.extend(["static const Entry entries[] = {", *entries, "};", ""])
    files["ricemath_finitefieldscodes_mex_table.h"] = "\n".join(table)
    files["+ricemath/+finitefieldscodes/version.m"] = (
        "function result = version()\n% VERSION Return the C library package version.\n"
        "% Usage: result = ricemath.finitefieldscodes.version(); no inputs or errors.\n"
        + COPYRIGHT
        + "    result = ricemath_finitefieldscodes_call('version');\nend\n"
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
