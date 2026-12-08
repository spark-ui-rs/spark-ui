#!/usr/bin/env python3
"""SHA-256 pin of the LLVM release that supplies libclang to the Windows Skia build (ADR-0036).

`mozangle` runs bindgen over the MSVC STL headers, and those refuse a Clang older than 22. The build takes its
libclang from `LIBCLANG_PATH` alone, so CI fetches the pinned LLVM archive, checks its SHA-256, extracts only
`libclang.dll` and the builtin headers, and exports that directory.

bindgen also runs the `clang` found on PATH (the image's LLVM), with the arguments of `BINDGEN_EXTRA_CLANG_ARGS`, to
list its include dirs, and appends each as `-isystem`. That list starts with the image's own builtin headers. They are
older than libclang and fail with it; the pinned copies placed before them would make `#include_next` land in the image's
copy, whose include guard is already set, so the ucrt behind it is never reached. `-resource-dir` makes that clang list
the pinned headers in the image's place, so each builtin header exists once, and libclang takes it as its own.

    llvm_pin.py fetch --dest D [--pin P]    download, verify, extract, export LIBCLANG_PATH and BINDGEN_EXTRA_CLANG_ARGS
                                            (D: absolute, empty)
    llvm_pin.py version [--pin P]           fails unless the libclang.dll of LIBCLANG_PATH reports the pinned version
                                            and BINDGEN_EXTRA_CLANG_ARGS leads with `-resource-dir` of the pinned tree

The Owner's confirmation of the digest is a message in person, recorded on the board; nothing here is that
confirmation. Standard library only; the network is `curl` with an argument list, through `skia_pin.download`.
"""

from __future__ import annotations

import argparse
import ctypes
import importlib.util
import os
import re
import shlex
import shutil
import sys
import tarfile
import tomllib
from dataclasses import dataclass
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
PIN_PATH = SCRIPT_DIR / "llvm-pin.toml"
SIZE_KEYS = ("archive_bytes", "member_max_bytes", "extract_max_bytes")
TARGET = "x86_64-pc-windows-msvc"
VERSION_RE = re.compile(r"[0-9]+\.[0-9]+\.[0-9]+")
DIGEST_RE = re.compile(r"[0-9a-f]{64}")
URL_TEMPLATE = "https://github.com/llvm/llvm-project/releases/download/llvmorg-{v}/clang%2Bllvm-{v}-{t}.tar.xz"
ARCHIVE_NAME = "llvm.tar.xz"
BINDGEN_ARGS = "BINDGEN_EXTRA_CLANG_ARGS"
NAME_MARKS = ("\\", ":", "\0")
DEST_MARKS = ("\n", "\r", "<<")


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
FAILURES = (PinError, OSError, tarfile.TarError)


@dataclass(frozen=True)
class Pin:
    version: str
    target: str
    sha256: str
    archive_bytes: int
    member_max_bytes: int
    extract_max_bytes: int

    @property
    def top(self) -> str:
        return f"clang+llvm-{self.version}-{self.target}"

    @property
    def major(self) -> str:
        return self.version.split(".")[0]

    def resource_dir(self, root: Path) -> str:
        """The clang resource directory of the pinned tree at root, in the form bindgen's argument list takes."""
        return (root / "lib" / "clang" / self.major).as_posix()


def read_pin(path: Path) -> Pin:
    try:
        with open(path, "rb") as handle:
            data = tomllib.load(handle)
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise PinError(f"{path}: unreadable ({error.__class__.__name__})") from error
    version, target, digest = data.get("version"), data.get("target"), data.get("sha256")
    if not (isinstance(version, str) and VERSION_RE.fullmatch(version)):
        raise PinError("version is not an exact MAJOR.MINOR.PATCH")
    if target != TARGET:
        raise PinError(f"target is not {TARGET}")
    if not (isinstance(digest, str) and DIGEST_RE.fullmatch(digest)):
        raise PinError("sha256 is not 64 lowercase hex digits")
    sizes = {}
    for key in SIZE_KEYS:
        value = data.get(key)
        if type(value) is not int or value <= 0:
            raise PinError(f"{key} is not a positive integer")
        sizes[key] = value
    return Pin(version, target, digest, **sizes)


def url(pin: Pin) -> str:
    return URL_TEMPLATE.format(v=pin.version, t=pin.target)


def check_version(reported: str, expected: str) -> bool:
    return re.fullmatch(rf"clang version {re.escape(expected)}(?: [^\n]*)?", reported) is not None


class CXString(ctypes.Structure):
    _fields_ = [("data", ctypes.c_void_p), ("private_flags", ctypes.c_uint)]


def libclang_version(dll: Path) -> str:
    library = ctypes.CDLL(str(dll))
    library.clang_getClangVersion.restype = CXString
    library.clang_getCString.argtypes = [CXString]
    library.clang_getCString.restype = ctypes.c_char_p
    library.clang_disposeString.argtypes = [CXString]
    handle = library.clang_getClangVersion()
    try:
        return library.clang_getCString(handle).decode("utf-8", "replace")
    finally:
        library.clang_disposeString(handle)


def resource_headers(pin: Pin, root: Path, bindgen_args: str | None) -> str:
    """The pinned include dir if bindgen's extra arguments lead with its resource dir and it holds the headers; else a PinError."""
    resource = pin.resource_dir(root)
    try:
        tokens = shlex.split(bindgen_args or "")
    except ValueError as error:
        raise PinError(f"{BINDGEN_ARGS} is not a shell word list ({error})") from error
    if tokens[:2] != ["-resource-dir", resource]:
        raise PinError(f"{BINDGEN_ARGS} is {bindgen_args!r}, it must start with -resource-dir {resource}")
    include = f"{resource}/include"
    if not Path(include, "stddef.h").is_file():
        raise PinError(f"{include}/stddef.h is not a file")
    return include


def version(pin_path: Path, libclang_dir: str | None, bindgen_args: str | None, load=libclang_version) -> int:
    try:
        pin = read_pin(pin_path)
        if not libclang_dir or not Path(libclang_dir).is_absolute():
            raise PinError("LIBCLANG_PATH is not an absolute directory")
        dll = Path(libclang_dir) / "libclang.dll"
        if not dll.is_file():
            raise PinError(f"{dll} is not a file")
        reported = load(dll)
        if not check_version(reported, pin.version):
            raise PinError(f"{dll} reports {reported!r}, the pin says {pin.version}")
        include = resource_headers(pin, Path(libclang_dir).parent, bindgen_args)
    except (PinError, OSError) as error:
        print(f"llvm_pin: {error}", file=sys.stderr)
        return 1
    print(f"libclang {dll}: {reported}")
    print(f"resource headers {include}")
    return 0


def member_path(name: str, top: str) -> str:
    """The path of an archive member below the top directory; any other shape of name is refused."""
    parts = name.split("/")
    if any(mark in name for mark in NAME_MARKS) or parts[0] != top or any(part in ("", ".", "..") for part in parts):
        raise PinError(f"member name {name!r} is not a plain path below {top}")
    return "/".join(parts[1:])


def wanted(relative: str, major: str) -> bool:
    return relative == "bin/libclang.dll" or relative.startswith(f"lib/clang/{major}/include/")


def extract(archive: Path, dest: Path, pin: Pin) -> None:
    """The allow-listed regular files of the archive into dest, under the size caps; anything odd stops it."""
    seen: set[str] = set()
    total = 0
    with tarfile.open(archive, "r:xz") as tar:
        for member in tar:
            if not (member.isreg() or member.isdir()):
                raise PinError(f"member {member.name!r} is not a regular file or a directory")
            relative = member_path(member.name, pin.top)
            if member.name in seen:
                raise PinError(f"member {member.name} is named twice")
            seen.add(member.name)
            if not (member.isreg() and wanted(relative, pin.major)):
                continue
            if member.size > pin.member_max_bytes:
                raise PinError(f"member {member.name} is {member.size} bytes, cap {pin.member_max_bytes}")
            total += member.size
            if total > pin.extract_max_bytes:
                raise PinError(f"extracted size passes {total} bytes, cap {pin.extract_max_bytes}")
            tar.extract(member.replace(name=relative, deep=False), path=dest, filter="data")
    for required in ("bin/libclang.dll", f"lib/clang/{pin.major}/include/stddef.h"):
        if f"{pin.top}/{required}" not in seen:
            raise PinError(f"missing member {pin.top}/{required}")


def clear(directory: Path) -> None:
    for entry in directory.iterdir():
        if entry.is_dir() and not entry.is_symlink():
            shutil.rmtree(entry)
        else:
            entry.unlink()


def export(root: Path, pin: Pin, env_file: str | None) -> None:
    values = {
        "LIBCLANG_PATH": str(root / "bin"),
        BINDGEN_ARGS: shlex.join(["-resource-dir", pin.resource_dir(root)]),
    }
    for name in values:
        print(f"{name} was: {os.environ.get(name) or 'unset'}")
    if env_file:
        with open(env_file, "a", encoding="utf-8") as handle:
            handle.writelines(f"{name}={value}\n" for name, value in values.items())
    else:
        for name, value in values.items():
            print(f"export {name}={value}")


def fetch(dest, pin_path: Path, env_file: str | None) -> int:
    dest = Path(dest)
    archive = dest / ARCHIVE_NAME
    try:
        if not hasattr(tarfile, "data_filter"):
            raise PinError("tarfile has no data filter (Python 3.12 or newer is needed); refusing to extract")
        if not dest.is_absolute() or any(mark in str(dest) for mark in DEST_MARKS):
            raise PinError(f"--dest {dest} is not an absolute path on one line without '<<'")
        if dest.exists() and any(dest.iterdir()):
            raise PinError(f"--dest {dest} is not empty")
        pin = read_pin(pin_path)
        dest.mkdir(parents=True, exist_ok=True)
        try:
            skia_pin.download(url(pin), archive, pin.archive_bytes)
            size = archive.stat().st_size
            if size != pin.archive_bytes:
                raise PinError(f"the archive is {size} bytes, the pin says {pin.archive_bytes}")
            actual = skia_pin.sha256_of(archive)
            if actual != pin.sha256:
                raise PinError(f"sha256 of the archive is {actual}, the pin says {pin.sha256}")
            extract(archive, dest, pin)
        except FAILURES:
            clear(dest)
            raise
        archive.unlink()
    except FAILURES as error:
        print(f"llvm_pin: {error}", file=sys.stderr)
        return 1
    export(dest, pin, env_file)
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("fetch", "version"):
        commands.add_parser(name).add_argument("--pin", type=Path, default=PIN_PATH)
    commands.choices["fetch"].add_argument("--dest", required=True)
    args = parser.parse_args(argv)
    if args.command == "fetch":
        return fetch(args.dest, args.pin, os.environ.get("GITHUB_ENV"))
    return version(args.pin, os.environ.get("LIBCLANG_PATH"), os.environ.get(BINDGEN_ARGS), libclang_version)


if __name__ == "__main__":
    sys.exit(main())
