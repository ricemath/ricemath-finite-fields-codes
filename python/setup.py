#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of capi/ with cargo and put it inside the platform wheel."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import setup
from setuptools.command.build_py import build_py
from setuptools.dist import Distribution

try:
    from setuptools.command.bdist_wheel import bdist_wheel
except ImportError:  # setuptools before 70.1 keeps the command in the wheel package
    from wheel.bdist_wheel import bdist_wheel

ROOT = Path(__file__).resolve().parent.parent
STEM = "ricemath_finite_fields_codes_capi"


def library_name() -> str:
    """Return the file name of the shared C library for this platform."""
    if sys.platform == "darwin":
        return f"lib{STEM}.dylib"
    if sys.platform == "win32":
        return f"{STEM}.dll"
    return f"lib{STEM}.so"


class BuildPyWithLibrary(build_py):
    """Run cargo and copy the shared C library into the build copy of the package."""

    def run(self) -> None:
        """Build the package files, then add _lib/<library name>."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is not on PATH; it is needed to build the C library"
            raise RuntimeError(message)
        # The workspace of the repository root, found from this file's own path.
        manifest = str(ROOT / "Cargo.toml")
        crate = "ricemath-finite-fields-codes-capi"
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest, "-p", crate],
        )
        target = os.environ.get("CARGO_BUILD_TARGET")
        target_dir = Path(os.environ.get("CARGO_TARGET_DIR", str(ROOT / "target")))
        release = target_dir / target / "release" if target else target_dir / "release"
        source = release / library_name()
        destination = Path(self.build_lib) / "pyrmfinitefieldscodes" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / library_name())


class BinaryDistribution(Distribution):
    """Mark the wheel as platform specific (py3-none-<platform>), never -any."""

    def has_ext_modules(self) -> bool:
        """Report a native part, so the wheel gets a platform tag."""
        return True


class BdistWheelPy3(bdist_wheel):
    """Tag the wheel py3-none-<platform>: ctypes needs no CPython ABI."""

    def get_tag(self) -> tuple[str, str, str]:
        """Keep the platform tag and drop the interpreter and ABI tags."""
        _, _, platform = super().get_tag()
        return "py3", "none", platform


setup(
    cmdclass={"build_py": BuildPyWithLibrary, "bdist_wheel": BdistWheelPy3},
    distclass=BinaryDistribution,
)
