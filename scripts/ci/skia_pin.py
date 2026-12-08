#!/usr/bin/env python3
"""SHA-256 pins of the prebuilt Skia archives (ADR-0005 § 7, § 13).

Skia is built from an archive of binaries that `skia-bindings` downloads at build time. CI never lets the
build script fetch an unverified archive: `fetch` downloads the archive named by the pin file, checks its
SHA-256 and exports `SKIA_BINARIES_URL` as a `file://` URL, the one way an archive reaches `build.rs`.

    skia_pin.py key --target T [--root D]       the binary key of T (cargo tree over D)
    skia_pin.py fetch --target T --dest D       download, verify, export (D: an absolute, empty directory)
    skia_pin.py record --target T               write the entry of T (the Owner's login, from maintainers.py)
    skia_pin.py confirm --target T              download again and compare; never writes
    skia_pin.py attest --base B --head H [--bootstrap]
                                                job `pin-attest`: check a pin change as data, from base's copy

The Owner's confirmation of a digest is a message in person, recorded on the board; nothing here, and nothing
in CI, is that confirmation. Standard library only; the network is `curl` with an argument list.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import re
import subprocess
import sys
import tempfile
import tomllib
from datetime import datetime, timezone
from pathlib import Path

SCRIPT_DIR = Path(__file__).resolve().parent
ROOT = SCRIPT_DIR.parents[1]
PIN_PATH = "scripts/ci/skia-binaries.toml"
BINDINGS = "external/rust-skia-bindings"
URL_TEMPLATE = "https://github.com/rust-skia/skia-binaries/releases/download/{tag}/skia-binaries-{key}.tar.gz"
NAME_RE = re.compile(r"^[0-9A-Za-z._-]+$")
DIGEST_RE = re.compile(r"^[0-9a-f]{64}$")
TARGET_RE = re.compile(r"^[a-z0-9_]+(-[a-z0-9_]+){1,3}$")
FEATURE_RE = re.compile(r'skia-bindings feature "([^"]+)"')
HEADER = (
    "# scripts/ci/skia-binaries.toml — SHA-256 pins of the prebuilt Skia archives (ADR-0005 § 7, § 13).\n"
    "# Written only by `skia_pin.py record`. recorded_by / confirmed_by are logins of .github/maintainers.toml,\n"
    "# checked against the base branch. They are not the confirmation: the Owner confirms each digest in person.\n"
)

# Feature names of build_support/features.rs, and how the key spells them.
KEY_FEATURES = {
    "pdf": "pdf", "gl": "gl", "egl": "egl", "x11": "x11", "wayland": "wayland", "vulkan": "vulkan",
    "metal": "metal", "d3d": "d3d", "ganesh": "ganesh", "graphite": "graphite", "textlayout": "textlayout",
    "svg": "svg", "skottie": "skottie", "webp-encode": "webpe", "webp-decode": "webpd",
    "embed-freetype": "ftembed", "freetype-woff2": "ftwoff2", "jpeg-encode": "jpege", "jpeg-decode": "jpegd",
}
FREETYPE_FEATURES = ("embed-freetype", "freetype-woff2")
# Features of the bindings that are not in the key.
OUTSIDE_KEY = {"binary-cache", "embed-icudtl", "jpeg", "webp", "gpu", "no-compile", "use-system-jpeg-turbo", "default"}


class PinError(Exception):
    """A finding that stops the command: printed to stderr, exit 1."""


def load_maintainers():
    """`maintainers.py` beside the running script: base's copy when base's script runs.

    Loaded by path: `python3 -I` leaves the script's directory off `sys.path`.
    """
    name = "skia_pin_maintainers"
    spec = importlib.util.spec_from_file_location(name, SCRIPT_DIR / "maintainers.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def load_record(root: Path):
    maintainers = load_maintainers()
    try:
        return maintainers.load(Path(root) / ".github/maintainers.toml")
    except (maintainers.MaintainersError, OSError) as error:
        raise PinError(str(error)) from error


def owner_of(root: Path) -> str:
    return load_record(root).owner


def uses_freetype(target: str) -> bool:
    return not any(part in target for part in ("windows", "apple", "darwin", "ios", "ohos"))


def key_from_tree(tree_text: str, short_hash: str, target: str, crt_static: bool = False) -> str:
    """The key `binaries.rs:key` builds: hash, target, the sorted features, `static`."""
    names = set(FEATURE_RE.findall(tree_text))
    unknown = names - KEY_FEATURES.keys() - OUTSIDE_KEY
    if unknown:
        raise PinError(f"unknown skia-bindings feature(s) {sorted(unknown)} → add them to KEY_FEATURES or OUTSIDE_KEY")
    keyed = names & KEY_FEATURES.keys()
    if not uses_freetype(target):
        keyed -= set(FREETYPE_FEATURES)
    parts = [short_hash, target]
    if keyed:
        parts.append("-".join(sorted(KEY_FEATURES[name] for name in keyed)))
    if crt_static:
        parts.append("static")
    return "-".join(parts)


def url(tag: str, key: str) -> str:
    for value in (tag, key):
        if not NAME_RE.match(value) or ".." in value:
            raise PinError(f"{value!r} is not a plain name → [0-9A-Za-z._-]+")
    return URL_TEMPLATE.format(tag=tag, key=key)


def cargo_tree(target: str, root: Path) -> str:
    """`cargo tree` over `root` in an empty directory with a minimal environment: nothing of the tree runs."""
    if not TARGET_RE.match(target):
        raise PinError(f"{target!r} is not a target triple")
    env = {name: os.environ[name] for name in ("PATH", "HOME", "CARGO_HOME", "RUSTUP_HOME") if name in os.environ}
    env.update({"RUSTUP_TOOLCHAIN": "stable", "RUSTC_WRAPPER": "", "CARGO_BUILD_RUSTC_WRAPPER": ""})
    command = ["cargo", "tree", "--locked", "--manifest-path", str(Path(root).resolve() / "Cargo.toml"), "-p", "spark-ui-skia",
               "-e", "features", "--target", target, "--features", "spark-ui-skia/prebuilt-only"]
    with tempfile.TemporaryDirectory() as empty:
        result = subprocess.run(command, cwd=empty, env=env, capture_output=True, text=True, check=False)
    if result.returncode != 0:
        raise PinError(f"cargo tree failed: {result.stderr.strip().splitlines()[-1:] or ['no message']}")
    return result.stdout


def short_hash(root: Path) -> str:
    try:
        info = json.loads((Path(root) / BINDINGS / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
        return info["git"]["sha1"][:20]
    except (OSError, ValueError, KeyError) as error:
        raise PinError(f"{BINDINGS}/.cargo_vcs_info.json unreadable ({error.__class__.__name__})") from error


def binding_tag(root: Path) -> str:
    try:
        with open(Path(root) / BINDINGS / "Cargo.toml", "rb") as handle:
            return tomllib.load(handle)["package"]["version"]
    except (OSError, ValueError, KeyError) as error:
        raise PinError(f"{BINDINGS}/Cargo.toml has no readable version ({error.__class__.__name__})") from error


def derive_key(target: str, root: Path, tree=cargo_tree) -> str:
    return key_from_tree(tree(target, root), short_hash(root), target)


def read_pins(path: Path) -> tuple[str | None, dict[str, dict]]:
    """The tag and the archives by target; a missing file has none. Parse errors stop the command."""
    try:
        with open(path, "rb") as handle:
            data = tomllib.load(handle)
    except FileNotFoundError:
        return None, {}
    except (OSError, tomllib.TOMLDecodeError) as error:
        raise PinError(f"{path}: unreadable ({error.__class__.__name__})") from error
    return data.get("tag"), {row.get("target", ""): row for row in data.get("archive", [])}


def entry_for(target: str, pin_path: Path) -> tuple[str, dict]:
    tag, archives = read_pins(pin_path)
    row = archives.get(target)
    if row is None or not tag:
        raise PinError(f"no pin for {target} in {pin_path} → run skia_pin.py record --target {target}")
    if not DIGEST_RE.match(str(row.get("sha256", ""))):
        raise PinError(f"the sha256 of {target} is not 64 lowercase hex digits")
    url(tag, str(row.get("key", "")))
    return tag, row


def download(address: str, out: Path, max_bytes: int | None = None) -> None:
    cap = [] if max_bytes is None else ["--max-filesize", str(max_bytes)]
    result = subprocess.run(["curl", "--proto", "=https", "--tlsv1.2", "-fsSL", "--retry", "3", *cap, "-o", str(out), address],
                            capture_output=True, text=True, check=False)
    if result.returncode != 0:
        out.unlink(missing_ok=True)
        raise PinError(f"download of {address} failed (curl exit {result.returncode})")


def sha256_of(path: Path) -> str:
    digest = hashlib.sha256()
    with open(path, "rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            digest.update(block)
    return digest.hexdigest()


def fetch(target: str, dest, pin_path, env_file) -> int:
    try:
        dest = Path(dest)
        if not dest.is_absolute() or "\n" in str(dest):
            raise PinError(f"--dest {dest} is not an absolute path on one line")
        if dest.exists() and any(dest.iterdir()):
            raise PinError(f"--dest {dest} is not empty")
        tag, row = entry_for(target, Path(pin_path))
        dest.mkdir(parents=True, exist_ok=True)
        archive = dest / f"skia-binaries-{row['key']}.tar.gz"
        download(url(tag, row["key"]), archive)
        actual = sha256_of(archive)
        if actual != row["sha256"]:
            archive.unlink()
            raise PinError(f"sha256 of the archive of {target} is {actual}, the pin says {row['sha256']}")
    except PinError as error:
        print(f"skia_pin: {error}", file=sys.stderr)
        return 1
    value = f"file://{dest}/skia-binaries-{{key}}.tar.gz"
    if env_file:
        with open(env_file, "a", encoding="utf-8") as handle:
            handle.write(f"SKIA_BINARIES_URL={value}\n")
    else:
        print(f"export SKIA_BINARIES_URL={value}")
    return 0


def render(tag: str, archives: dict[str, dict]) -> str:
    rows = "".join(
        f'\n[[archive]]\ntarget = "{row["target"]}"\nkey = "{row["key"]}"\nsha256 = "{row["sha256"]}"\n'
        f'recorded = "{row["recorded"]}"\nrecorded_by = "{row["recorded_by"]}"\nconfirmed_by = "{row["confirmed_by"]}"\n'
        for _, row in sorted(archives.items()))
    return f'{HEADER}tag = "{tag}"\n{rows}'


def record(target: str, root, pin_path, tree=cargo_tree, today: str | None = None) -> int:
    try:
        root = Path(root)
        owner = owner_of(root)
        key = derive_key(target, root, tree)
        tag = binding_tag(root)
        with tempfile.TemporaryDirectory() as scratch:
            archive = Path(scratch) / "archive.tar.gz"
            download(url(tag, key), archive)
            digest = sha256_of(archive)
        _, archives = read_pins(Path(pin_path))
        archives[target] = {"target": target, "key": key, "sha256": digest,
                            "recorded": today or datetime.now(timezone.utc).strftime("%Y-%m-%d"),
                            "recorded_by": owner, "confirmed_by": owner}
        Path(pin_path).parent.mkdir(parents=True, exist_ok=True)
        Path(pin_path).write_text(render(tag, archives), encoding="utf-8")
    except PinError as error:
        print(f"skia_pin: {error}", file=sys.stderr)
        return 1
    print(f"recorded {target} {key} {digest}")
    return 0


def confirm(target: str, pin_path) -> int:
    """Information for the Owner: an independent download compared with the pin. It never writes."""
    try:
        tag, row = entry_for(target, Path(pin_path))
        with tempfile.TemporaryDirectory() as scratch:
            archive = Path(scratch) / "archive.tar.gz"
            download(url(tag, row["key"]), archive)
            actual = sha256_of(archive)
    except PinError as error:
        print(f"skia_pin: {error}", file=sys.stderr)
        return 1
    verdict = "match" if actual == row["sha256"] else "mismatch"
    print(f"{target} {row['key']} {actual} pinned {row['recorded']}: {verdict}")
    return 0 if verdict == "match" else 1


def summary_lines(added: list[dict], removed: list[dict], maintainers_note: str | None) -> list[str]:
    lines = ["### Owner confirmation: NOT checked by CI (ADR-0005 § 13)", "",
             "The Owner confirms each line below in person, on the board. Nothing here is that confirmation.", ""]
    lines += [f"- {row['target']} {row['key']} {row['sha256']}" for row in added]
    lines += [f"- removed {row['target']} {row['key']}" for row in removed]
    if maintainers_note:
        lines += ["", f"- {maintainers_note}"]
    return lines


def maintainers_change(maintainers, base: Path, head: Path) -> str | None:
    base_file, head_file = base / ".github/maintainers.toml", head / ".github/maintainers.toml"
    before = base_file.read_text(encoding="utf-8") if base_file.exists() else None
    after = head_file.read_text(encoding="utf-8") if head_file.exists() else None
    if before == after:
        return None
    try:
        old, new = maintainers.loads(before or "", "base"), maintainers.loads(after or "", "head")
        keys = [name for name in ("owner", "maintainers") if getattr(old, name) != getattr(new, name)]
    except maintainers.MaintainersError:
        keys = ["owner", "maintainers"]
    return f".github/maintainers.toml changed: {', '.join(keys)} → the base owner confirms it in person"


def attest(base, head, bootstrap: bool = False, tree=cargo_tree) -> int:
    base, head = Path(base), Path(head)
    maintainers = load_maintainers()
    problems: list[str] = []
    try:
        record = load_record(base)
        owner = record.owner
        recorders = (owner, *record.maintainers)
        author = os.environ.get("PR_AUTHOR", "")
        if not maintainers.LOGIN_RE.match(author):
            raise PinError(f"PR_AUTHOR {author!r} is not a login")
        _, before = read_pins(base / PIN_PATH)
        _, after = read_pins(head / PIN_PATH)
    except PinError as error:
        print(f"skia_pin: {error}", file=sys.stderr)
        return 1
    if bootstrap:
        print("bootstrap: this PR supplies the checker")
    added = [row for target, row in sorted(after.items()) if before.get(target) != row]
    removed = [row for target, row in sorted(before.items()) if target not in after]
    note = maintainers_change(maintainers, base, head)
    if note or removed:
        try:
            load_record(head)
        except PinError as error:
            problems.append(f"head .github/maintainers.toml: {error}")
    if not (added or removed or note):
        print("skia_pin: no pin or maintainers change")
        return 0
    if (added or removed) and author != owner:
        problems.append(f"PR author {author} is not the owner {owner} of the base maintainers.toml")
    for row in added:
        problems += check_archive(row, owner, recorders, head, tree)
    for problem in problems:
        print(f"skia_pin: {problem}", file=sys.stderr)
    write_summary(summary_lines(added, removed, note))
    return 1 if problems else 0


def check_archive(row: dict, owner: str, recorders: tuple[str, ...], head: Path, tree) -> list[str]:
    target = str(row.get("target", ""))
    problems = []
    if row.get("recorded_by") not in recorders:
        problems.append(f"{target}: recorded_by is {row.get('recorded_by')!r}, not a login of base maintainers.toml")
    if row.get("confirmed_by") != owner:
        problems.append(f"{target}: confirmed_by is {row.get('confirmed_by')!r}, the base owner is {owner}")
    try:
        derived = derive_key(target, head, tree)
        if row.get("key") != derived:
            problems.append(f"{target}: key {row.get('key')} is not the derived key {derived}")
        if not DIGEST_RE.match(str(row.get("sha256", ""))):
            problems.append(f"{target}: sha256 is not 64 lowercase hex digits")
        else:
            with tempfile.TemporaryDirectory() as scratch:
                archive = Path(scratch) / "archive.tar.gz"
                download(url(binding_tag(head), derived), archive)
                if sha256_of(archive) != row["sha256"]:
                    problems.append(f"{target}: the sha256 of a second download differs from the pin")
    except PinError as error:
        problems.append(f"{target}: {error}")
    return problems


def write_summary(lines: list[str]) -> None:
    path = os.environ.get("GITHUB_STEP_SUMMARY")
    if path:
        with open(path, "a", encoding="utf-8") as handle:
            handle.write("\n".join(lines) + "\n")


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = parser.add_subparsers(dest="command", required=True)
    for name in ("key", "fetch", "record", "confirm"):
        command = commands.add_parser(name)
        command.add_argument("--target", required=True)
        if name in ("key", "record"):
            command.add_argument("--root", type=Path, default=ROOT)
    commands.choices["fetch"].add_argument("--dest", required=True)
    attestation = commands.add_parser("attest")
    attestation.add_argument("--base", type=Path, required=True)
    attestation.add_argument("--head", type=Path, required=True)
    attestation.add_argument("--bootstrap", action="store_true")
    args = parser.parse_args(argv)
    if args.command == "attest":
        return attest(args.base, args.head, args.bootstrap)
    pin_path = ROOT / PIN_PATH
    if args.command == "key":
        try:
            print(derive_key(args.target, args.root))
        except PinError as error:
            print(f"skia_pin: {error}", file=sys.stderr)
            return 1
        return 0
    if args.command == "fetch":
        return fetch(args.target, args.dest, pin_path, os.environ.get("GITHUB_ENV"))
    if args.command == "record":
        return record(args.target, args.root, args.root / PIN_PATH)
    return confirm(args.target, pin_path)


if __name__ == "__main__":
    sys.exit(main())
