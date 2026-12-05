"""The README against the tree: every relative link resolves and every `cargo -p` names a workspace package."""

from __future__ import annotations

import fnmatch
import importlib.util
import os
import posixpath
import re
import subprocess
import tomllib
from collections.abc import Collection, Mapping
from pathlib import Path

README = "README.md"
MANIFEST = "Cargo.toml"
FENCE = "```"
CODE_SPAN = re.compile(r"`[^`]*`")
LINK = re.compile(r'!?\[[^\]]*\]\(([^)\s]+)(?:\s+"[^"]*")?\)')
SCHEME = re.compile(r"[A-Za-z][A-Za-z0-9+.-]*:")
CARGO = re.compile(r"\bcargo\b(.*)$")
PACKAGE_FLAG = re.compile(r"(?<!\S)(?:-p|--package)(?:=|\s+)([\w.-]+)")


def tracked_files(root: Path) -> set[str]:
    environment = {name: value for name, value in os.environ.items() if not name.startswith("GIT_")}
    listing = subprocess.run(
        ["git", "ls-files", "-z"], cwd=root, env=environment, check=True, capture_output=True, text=True
    ).stdout
    return {path for path in listing.split("\0") if path}


def private_entries(root: Path) -> tuple[str, ...]:
    """The paths dropped from the public tree, read by the parser of the trim tooling."""
    path = root / "scripts" / "trim" / "private_only.py"
    spec = importlib.util.spec_from_file_location("private_only", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.parse((root / module.FILE).read_text(encoding="utf-8"))


def public_files(files: Collection[str], private: tuple[str, ...]) -> set[str]:
    prefixes = [entry.rstrip("/") for entry in private]
    return {
        path for path in files if not any(path == prefix or path.startswith(prefix + "/") for prefix in prefixes)
    }


def workspace_packages(manifests: Mapping[str, str]) -> set[str]:
    """The names of the packages the root manifest lists in `members`, less those in `exclude`."""
    root = tomllib.loads(manifests[MANIFEST])
    workspace = root.get("workspace", {})
    members = workspace.get("members", [])
    excluded = workspace.get("exclude", [])

    def listed(directory: str, patterns: list[str]) -> bool:
        return any(
            directory.count("/") == pattern.count("/") and fnmatch.fnmatchcase(directory, pattern)
            for pattern in patterns
        )

    names = {root["package"]["name"]} if "package" in root else set()
    for path, text in manifests.items():
        directory = path.removesuffix("/" + MANIFEST)
        if path != directory and listed(directory, members) and not listed(directory, excluded):
            names.add(tomllib.loads(text)["package"]["name"])
    return names


def problems(readme: str, files: Collection[str], packages: Collection[str]) -> list[str]:
    found = []
    fenced = False
    for number, line in enumerate(readme.splitlines(), 1):
        if line.lstrip().startswith(FENCE):
            fenced = not fenced
        elif not fenced:
            for target in LINK.findall(CODE_SPAN.sub("", line)):
                if not _resolves(target, files):
                    found.append(f"{README}:{number} — link {target} does not resolve → a path of the tree")
        command = CARGO.search(line)
        for name in PACKAGE_FLAG.findall(command.group(1)) if command else ():
            if name not in packages:
                found.append(f"{README}:{number} — cargo -p {name} names no workspace package → a package of it")
    return found


def _resolves(target: str, files: Collection[str]) -> bool:
    if SCHEME.match(target) or target.startswith(("#", "/")):
        return True
    path = posixpath.normpath(re.split(r"[#?]", target, maxsplit=1)[0])
    return path in files or any(name.startswith(path + "/") for name in files)


def check(root: Path, files: Collection[str]) -> list[str]:
    manifests = {
        path: (root / path).read_text(encoding="utf-8")
        for path in files
        if path == MANIFEST or path.endswith("/" + MANIFEST)
    }
    readme = (root / README).read_text(encoding="utf-8")
    return problems(readme, files, workspace_packages(manifests))
