#!/usr/bin/env python3
"""SHA-256 pin of the LLVM release that supplies libclang to the Windows Skia build (ADR-0036).

`mozangle` runs bindgen over the MSVC STL headers, and those refuse a Clang older than 22. The build takes its
libclang from `LIBCLANG_PATH` alone, so CI fetches the pinned LLVM archive, checks its SHA-256, extracts only
`libclang.dll` and the builtin headers, and exports that directory.

    llvm_pin.py fetch --dest D [--pin P]    download, verify, extract, export LIBCLANG_PATH (D: absolute, empty)
    llvm_pin.py version [--pin P]           the version the libclang.dll of LIBCLANG_PATH reports; fails unless pinned

The Owner's confirmation of the digest is a message in person, recorded on the board; nothing here is that
confirmation. Standard library only; the network is `curl` with an argument list, through `skia_pin.download`.
"""

from __future__ import annotations

import importlib.util
import sys
import tarfile
from dataclasses import dataclass
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
PIN_PATH = SCRIPT_DIR / "llvm-pin.toml"
SIZE_KEYS = ("archive_bytes", "member_max_bytes", "extract_max_bytes")


def load_skia_pin():
    """`skia_pin.py` beside this script: its download, digest and error type. Loaded by path (`python3 -I`)."""
    name = "llvm_pin_skia_pin"
    spec = importlib.util.spec_from_file_location(name, SCRIPT_DIR / "skia_pin.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


skia_pin = load_skia_pin()
PinError = skia_pin.PinError


@dataclass(frozen=True)
class Pin:
    version: str
    target: str
    sha256: str
    archive_bytes: int
    member_max_bytes: int
    extract_max_bytes: int


def read_pin(path: Path) -> Pin:
    raise NotImplementedError


def url(pin: Pin) -> str:
    raise NotImplementedError


def check_version(reported: str, expected: str) -> bool:
    raise NotImplementedError


def libclang_version(dll: Path) -> str:
    raise NotImplementedError


def version(pin_path: Path, libclang_dir: str | None, load=libclang_version) -> int:
    raise NotImplementedError


def fetch(dest, pin_path: Path, env_file: str | None) -> int:
    raise NotImplementedError


def main(argv=None) -> int:
    raise NotImplementedError


if __name__ == "__main__":
    sys.exit(main())
