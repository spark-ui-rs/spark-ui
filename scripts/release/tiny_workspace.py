"""A tiny Cargo workspace of path dependencies, for the tests that run the real `cargo` (T-000028).

Two member crates and one crate outside the workspace that stands for a third-party dependency; nothing here
reaches a registry, so cargo runs offline.
"""

from __future__ import annotations

import shutil
import subprocess
import tempfile
import unittest
from pathlib import Path

VERSION = "0.6.0-preview.1"
EXTERNAL_VERSION = "1.2.3"

needs_cargo = unittest.skipUnless(shutil.which("cargo"), "cargo is not on PATH (the Clippy job of ci.yml installs it before the release tests)")

_MEMBER = '[package]\nname = "{name}"\nversion.workspace = true\nedition.workspace = true\npublish = false\n{dependencies}'


def sources() -> dict[str, str]:
    return {
        "Cargo.toml": (
            '[workspace]\nmembers = ["crates/a", "crates/b"]\nexclude = ["vendor/ext"]\nresolver = "2"\n\n'
            f'[workspace.package]\nversion = "{VERSION}"\nedition = "2021"\n\n'
            f'[workspace.dependencies]\na = {{ version = "={VERSION}", path = "crates/a" }}\nb = {{ version = "={VERSION}", path = "crates/b" }}\n'
        ),
        "crates/a/Cargo.toml": _MEMBER.format(name="a", dependencies='\n[dependencies]\nb.workspace = true\next = { path = "../../vendor/ext" }\n'),
        "crates/a/src/lib.rs": "",
        "crates/b/Cargo.toml": _MEMBER.format(name="b", dependencies=""),
        "crates/b/src/lib.rs": "",
        "vendor/ext/Cargo.toml": f'[package]\nname = "ext"\nversion = "{EXTERNAL_VERSION}"\nedition = "2021"\n',
        "vendor/ext/src/lib.rs": "",
        ".gitignore": "target\n",
    }


def write(directory: Path) -> None:
    for name, text in sources().items():
        target = directory / name
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_text(text)
    subprocess.run(["cargo", "generate-lockfile", "--offline"], cwd=directory, check=True, capture_output=True)


def files_with_lock() -> dict[str, str]:
    """The sources and the `Cargo.lock` cargo wrote for them, as a repository would hold them."""
    with tempfile.TemporaryDirectory() as root:
        write(Path(root))
        return {**sources(), "Cargo.lock": (Path(root) / "Cargo.lock").read_text()}


def lock_entry(lock: str, name: str) -> str:
    """The `[[package]]` block of one crate in a `Cargo.lock`."""
    for block in lock.split("[[package]]\n"):
        if block.startswith(f'name = "{name}"\n'):
            return block
    raise AssertionError(f"no {name} in the lock:\n{lock}")


def locked_metadata(directory: Path) -> subprocess.CompletedProcess[str]:
    return subprocess.run(["cargo", "metadata", "--format-version", "1", "--locked", "--offline"], cwd=directory, capture_output=True, text=True, check=False)
