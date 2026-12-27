# Copyright (c) 2026 Kevin J. Rice
# Usage: python3 -I tools/python/check_wheel_licences.py FOLDER
# Opens each .whl in FOLDER and stops when its *.dist-info/licenses/ lacks LICENSE-MIT,
# LICENSE-APACHE or NOTICE, or when one differs from the repository root file (line ends compared
# as LF, because Windows can change them).
"""Check that each wheel in a folder carries the licence files of the repository root."""
import pathlib
import sys
import zipfile

NAMES = ("LICENSE-MIT", "LICENSE-APACHE", "NOTICE")


def normalise(data: bytes) -> bytes:
    """Return the bytes with Windows line ends (CRLF) turned into LF."""
    return data.replace(b"\r\n", b"\n")


def problems(wheel: pathlib.Path, root: pathlib.Path) -> list[str]:
    """Return one message per licence file that is missing from or differs in the wheel."""
    found = []
    with zipfile.ZipFile(wheel) as archive:
        names = archive.namelist()
        for name in NAMES:
            inside = [n for n in names if n.endswith(".dist-info/licenses/" + name)]
            if len(inside) != 1:
                found.append(f"{wheel.name}: {name} not found once in *.dist-info/licenses/")
                continue
            if normalise(archive.read(inside[0])) != normalise((root / name).read_bytes()):
                found.append(f"{wheel.name}: {name} differs from the root file")
    return found


def main(argv: list[str]) -> int:
    """Check every wheel in the folder named by argv[1]; return 0 when all pass."""
    if len(argv) != 2:
        print("usage: check_wheel_licences.py FOLDER", file=sys.stderr)
        return 2
    root = pathlib.Path(__file__).resolve().parents[2]
    wheels = sorted(pathlib.Path(argv[1]).glob("*.whl"))
    if not wheels:
        print(f"check_wheel_licences: no wheel in {argv[1]}", file=sys.stderr)
        return 1
    bad = [p for wheel in wheels for p in problems(wheel, root)]
    if bad:
        print("\n".join(bad), file=sys.stderr)
        return 1
    print(f"check_wheel_licences: {len(wheels)} wheel(s) carry the licence files")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
