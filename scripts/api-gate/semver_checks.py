#!/usr/bin/env python3
"""The API gate of the signatures: cargo-semver-checks against a baseline (docs/release.md,
"API stability").

Within a minor version the public API of the published crates only grows. This script runs
`cargo semver-checks` for every published crate that the baseline has, with the release type
`minor` (additions allowed, nothing removed or changed). The repository has no published baseline
release yet: without `--baseline-rev` the gate prints "no published baseline release" and passes.
The first public release becomes the baseline (T-000024).

    semver_checks.py                 print the note and pass
    semver_checks.py --baseline-rev <commit> --packages <a,b,..> [--release-type <type>]
                                     the `api-signature` job of a pull request: compare the packages with the
                                     sources of <commit> (the base of the push)
    semver_checks.py --baseline-rev ... --list
                                     print the baseline and the crates it checks, run nothing
    semver_checks.py --baseline-rev ... --baseline-only
                                     document the baseline into BASELINE_DOCS, check nothing (CI)

cargo-semver-checks compares the rustdoc JSON of a crate with that of the baseline. Left to itself
it builds both for each crate on its own, compiling the dependencies again for every one of the
published crates. The script instead documents all of them in one `cargo doc` (the dependencies are
checked once) for the sources of the pull request and for the baseline, which a worktree of the
baseline commit provides, and then runs cargo-semver-checks on the two JSON files of each crate.
Both sides are documented the same way, with the features cargo unifies for the published crates
together. The documentation of the baseline is kept in `BASELINE_DOCS` (target/api-gate/baseline),
which CI caches by the baseline commit and the rustc version.

A crate the baseline does not have (one that joined after it) is not checked.

The lints `constructible_struct_adds_field` and `repr_c_plain_struct_fields_reordered` are not
counted for the virtual tables of the classes (`*VTable` structs, which `spark_class!` writes):
they are the dispatch machinery of the class model, every new virtual member adds a field to them,
and no application constructs one. The lint `constructible_struct_adds_field` is not counted
either for the metadata structs `MarkupType` (spark-ui-base) and `TypeModel` (spark-ui-build-scan):
they are built only through `MarkupType::new` and `TypeModel::new` with the struct update syntax,
and the compiler metadata grows with the markup compiler. The lint `enum_variant_added` is not
counted for the enum `GraphicsEffect` (spark-ui-base), the effect descriptions of the WinUI
composition API, which gain the Win2D effects of the materials within 0.4 (owner decision,
2026-10-30, #325); it becomes `#[non_exhaustive]` in 0.5. Every other result counts. The defaults of properties, which no signature shows, are
guarded by the snapshot test `property_defaults_tests` of `spark-ui-controls`.

The baseline is the commit of `--baseline-rev`, a full commit id.
`--packages` limits the crates checked to those named (comma-separated, from `signature_diff.py
--changed-libs`); an empty list checks nothing and passes.

Only the standard library, `git`, and the `cargo` and `cargo-semver-checks` on PATH.
"""

import json
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# Lints that are not counted for the virtual tables of the classes (`*VTable` structs written by
# `spark_class!`): a new virtual member adds a field to the table and may move the others.
VTABLE_LINTS = {"constructible_struct_adds_field", "repr_c_plain_struct_fields_reordered"}
VTABLE_ITEM = re.compile(r"\b\w+VTable\.")
# The metadata structs that are built only through their constructor and the struct update syntax
# (`MarkupType { .., ..MarkupType::new(..) }`, `TypeModel::new`): a new field of one is not
# counted (docs/porting/winui-theme/DEVIATIONS.md, "API gate"). By crate, the struct.
METADATA_STRUCTS = {"spark-ui-base": "MarkupType", "spark-ui-build-scan": "TypeModel"}
# The enums whose new variants are not counted within 0.4 (owner decision, 2026-10-30, #325: the
# Win2D effects of the WinUI materials); each becomes `#[non_exhaustive]` in 0.5. By crate, the enum.
OPEN_ENUMS = {"spark-ui-base": "GraphicsEffect"}
# The rustdoc JSON of the pull request and of the baseline, and the worktree of the baseline.
GATE_DIR = os.path.join(ROOT, "target", "api-gate")
BASELINE_DOCS = os.path.join(GATE_DIR, "baseline")
CURRENT_DOCS = os.path.join(GATE_DIR, "current")
BASELINE_TREE = os.path.join(GATE_DIR, "baseline-tree")
COMMIT = re.compile(r"[0-9a-f]{40}")
FAILURE = re.compile(r"^--- (failure|warning) (\S+):")
PROGRESS = re.compile(r"^(Building|Built|Parsing|Parsed|Checking|Checked|Finished|Summary|Warning|Compiling|Updating|Downloading|Downloaded|Cloning|Resolving)\b")


def is_metadata_struct(crate, item):
    """Whether `item` (a field of the listing) is a field of a metadata struct of `crate`."""
    struct = METADATA_STRUCTS.get(crate)
    return struct is not None and re.search(r"\b" + struct + r"\.", item) is not None


def is_open_enum_variant(crate, item):
    """Whether `item` (a variant of the listing, `variant Enum:Variant in ...`) is a variant of an
    enum of `crate` whose new variants are not counted."""
    enum = OPEN_ENUMS.get(crate)
    return enum is not None and re.search(r"\bvariant " + enum + r":", item) is not None


# The colours of a terminal (CI sets CARGO_TERM_COLOR=always): the output is read without them.
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def counted_failures(output, crate=None):
    """The failures of the output of cargo-semver-checks that count: (crate, lint, item)."""
    kind, lint, listing, failures = None, None, False, []
    for line in ANSI.sub("", output).splitlines():
        checking = re.search(r"Checking (\S+) v\S+ -> ", line)
        if checking:
            # From rustdoc JSON the crate is `<unknown>`: it stays the crate being checked.
            if checking.group(1) != "<unknown>":
                crate = checking.group(1)
            listing = False
            continue
        header = FAILURE.match(line.strip())
        if header:
            kind, lint, listing = header.group(1), header.group(2), False
            continue
        if line.strip() == "Failed in:":
            listing = True
            continue
        if listing:
            item = line.strip()
            if not item:
                listing = False
                continue
            if PROGRESS.match(item):
                # The progress of the next crate, written between the results.
                continue
            if kind != "failure":
                continue
            if lint in VTABLE_LINTS and VTABLE_ITEM.search(item):
                continue
            if lint == "constructible_struct_adds_field" and is_metadata_struct(crate, item):
                continue
            if lint == "enum_variant_added" and is_open_enum_variant(crate, item):
                continue
            failures.append((crate, lint, item))
    return failures


def git(*args, check=True):
    return subprocess.run(["git", *args], cwd=ROOT, check=check, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)


def packages():
    output = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=ROOT, check=True, stdout=subprocess.PIPE
    ).stdout
    return json.loads(output)["packages"]


def in_baseline(rev, package):
    """Whether the baseline has the crate: its manifest at the same path, with the same name."""
    manifest = os.path.relpath(package["manifest_path"], ROOT)
    shown = git("show", f"{rev}:{manifest}", check=False)
    if shown.returncode != 0:
        return False
    return f'name = "{package["name"]}"' in shown.stdout


def rustc_version():
    return subprocess.run(["rustc", "-V"], check=True, stdout=subprocess.PIPE, text=True).stdout.strip()


def library_names(root, names):
    """The library target of each package of `names` in the workspace at `root`: package -> crate."""
    output = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=root, check=True, stdout=subprocess.PIPE
    ).stdout
    libraries = {}
    for package in json.loads(output)["packages"]:
        if package["name"] not in names:
            continue
        for target in package["targets"]:
            if {"lib", "proc-macro", "rlib"} & set(target["kind"]):
                libraries[package["name"]] = target["name"].replace("-", "_")
    return libraries


def document(root, names, out_dir):
    """The rustdoc JSON of the libraries of `names` at `root`, in one cargo invocation, copied to
    `out_dir`: package -> path of its JSON."""
    target = os.path.join(GATE_DIR, "target-" + os.path.basename(out_dir))
    env = dict(os.environ)
    env["RUSTC_BOOTSTRAP"] = "1"
    env["RUSTDOCFLAGS"] = (env.get("RUSTDOCFLAGS", "") + " -Z unstable-options --output-format json").strip()
    env["CARGO_TARGET_DIR"] = target
    libraries = library_names(root, set(names))
    command = ["cargo", "doc", "--no-deps", "--lib"]
    for name in sorted(libraries):
        command += ["--package", name]
    print(f"Documenting {len(libraries)} crates in {root}", flush=True)
    subprocess.run(command, cwd=root, env=env, check=True)
    os.makedirs(out_dir, exist_ok=True)
    docs = {}
    for name, library in libraries.items():
        source = os.path.join(target, "doc", f"{library}.json")
        destination = os.path.join(out_dir, f"{name}.json")
        shutil.copyfile(source, destination)
        docs[name] = destination
    return docs


def baseline_docs(rev, names):
    """The rustdoc JSON of the baseline, from BASELINE_DOCS when it was made for this baseline and
    this rustc (the cache of CI), and otherwise documented in a worktree of the baseline."""
    stamp_path = os.path.join(BASELINE_DOCS, "STAMP")
    stamp = f"{rev} {rustc_version()}"
    if os.path.exists(stamp_path) and open(stamp_path).read().strip() == stamp:
        docs = {name: os.path.join(BASELINE_DOCS, f"{name}.json") for name in names}
        if all(os.path.exists(path) for path in docs.values()):
            print(f"Baseline documentation from {BASELINE_DOCS}")
            return docs
    shutil.rmtree(BASELINE_DOCS, ignore_errors=True)
    if os.path.exists(BASELINE_TREE):
        git("worktree", "remove", "--force", BASELINE_TREE, check=False)
        shutil.rmtree(BASELINE_TREE, ignore_errors=True)
    git("worktree", "add", "--detach", BASELINE_TREE, rev)
    try:
        docs = document(BASELINE_TREE, names, BASELINE_DOCS)
    finally:
        git("worktree", "remove", "--force", BASELINE_TREE, check=False)
    with open(stamp_path, "w") as file:
        file.write(stamp + "\n")
    return docs


def option(argv, flag):
    """The value after `flag` in `argv`, or None when the flag is absent."""
    if flag not in argv:
        return None
    at = argv.index(flag) + 1
    if at >= len(argv):
        raise ValueError(f"{flag} needs a value")
    return argv[at]


def main(argv):
    try:
        pinned, wanted = option(argv, "--baseline-rev"), option(argv, "--packages")
        release_type = option(argv, "--release-type") or "minor"
    except ValueError as error:
        print(f"error: {error}", file=sys.stderr)
        return 2
    if pinned is not None and (not COMMIT.fullmatch(pinned) or wanted is None):
        print("error: --baseline-rev takes a full commit id and needs --packages", file=sys.stderr)
        return 2
    if pinned is None:
        print(
            "no published baseline release: the gate compares nothing until the first public release is the "
            "baseline (--baseline-rev compares with a commit)."
        )
        return 0
    rev = pinned
    if git("cat-file", "-e", f"{rev}^{{commit}}", check=False).returncode != 0:
        print(
            f"error: the baseline {rev} is not in the clone; fetch it (git fetch origin {rev})",
            file=sys.stderr,
        )
        return 2
    published = [p for p in packages() if p["publish"] is None]
    names = set(filter(None, wanted.split(",")))
    if not names:
        print("No package to check: no library crate changed.")
        return 0
    published = [p for p in published if p["name"] in names]
    checked = sorted(p["name"] for p in published if in_baseline(rev, p))
    skipped = sorted(p["name"] for p in published if p["name"] not in checked)

    print(f"Baseline: {rev}")
    print(f"Checked ({len(checked)}): {' '.join(checked)}")
    print(f"Not in the baseline ({len(skipped)}): {' '.join(skipped) or '-'}")
    if "--list" in argv:
        return 0
    if not checked:
        print("No published library crate to check.")
        return 0

    baseline = baseline_docs(rev, checked)
    if "--baseline-only" in argv:
        return 0
    current = document(ROOT, checked, CURRENT_DOCS)
    failures, errors = [], []
    for name in checked:
        if name not in current or name not in baseline:
            continue
        command = [
            "cargo",
            "semver-checks",
            "check-release",
            "--baseline-rustdoc",
            baseline[name],
            "--current-rustdoc",
            current[name],
            "--release-type",
            release_type,
        ]
        print(f"Checking {name}", flush=True)
        result = subprocess.run(
            command,
            cwd=ROOT,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            env={**os.environ, "CARGO_TERM_COLOR": "never"},
        )
        crate_failures = counted_failures(result.stdout, name)
        if result.returncode != 0 and not crate_failures and "Summary semver requires" not in ANSI.sub("", result.stdout):
            errors.append(name)
        if result.returncode != 0 or crate_failures:
            sys.stdout.write(result.stdout)
        failures += crate_failures
    print()
    if failures:
        print(f"API gate: {len(failures)} breaking change(s) since the baseline:")
        for crate, lint, item in failures:
            print(f"  {crate}: {lint}: {item}")
        return 1
    if errors:
        print(f"API gate: cargo-semver-checks failed without a semver result for {', '.join(errors)}")
        return 1
    print("API gate: no breaking change (the lints of the *VTable structs of the class model are not counted)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
