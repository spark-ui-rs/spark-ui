"""Compare the findings of a clippy run with the recorded baseline (ADR-0029 r13).

`check` fails when a (lint, path) pair has more findings than `clippy-baseline.tsv` records, or when the run did
not compile. `write` records the baseline from one or more JSON runs: the highest count per (lint, path).

A path never names the machine: a build script's OUT_DIR file is `<OUT_DIR:package>/relative`, a toolchain source file
is `<rust-src>/library/...`. Any other absolute path on a finding, or in a baseline row, is malformed input (exit 2).

`run` is `check` for a cargo command it starts itself: it keeps cargo's JSON on stdout, passes cargo's stderr through
live and, when cargo failed without a compiler message, prints the last lines of that stderr. `--base-rev` reads the
base baseline from a commit with git.

The input is `cargo clippy --message-format=json`. Reads files (and, for `--base-rev`, git); no network. Exit 0 = ok,
1 = the gate fails, 2 = an input is malformed or cargo cannot be started (stderr: `clippy_gate: <detail>`).
"""

import argparse
import collections
import functools
import json
import re
import secrets
import subprocess
import sys
import tempfile
from pathlib import Path

import gitiso

HEADER = "lint\tpath\tcount"
COUNT = re.compile(r"[1-9][0-9]*")
RUSTC_ERROR = re.compile(r"E[0-9]{4}")
NO_SPAN = "<no span>"
OUT_DIR = re.compile(r"(?:^|/)build/(?P<package>[A-Za-z0-9_.-]+?)[-/][0-9a-f]{16}/out/(?P<rest>.+)")
RUST_SRC = re.compile(r"(?:/lib/rustlib/src/rust/|^/rustc/[0-9a-f]{40}/)(?P<rest>library/.+)")
ABSOLUTE = re.compile(r"/|[A-Za-z]:/")
EPILOGUE = "aborting due to"
BASE_BASELINE = "scripts/ci/clippy-baseline.tsv"
REV = re.compile(r"[0-9a-f]{40}")
TAIL_LINES = 40
TAIL_LINE_LIMIT = 500
NO_STDERR = "cargo printed nothing on stderr"


class InputError(Exception):
    """An input file that cannot be used."""


def normalise_path(path):
    """A path without the machine in it: a build script's OUT_DIR and the toolchain source get a placeholder root."""
    out_dir = OUT_DIR.search(path)
    if out_dir:
        return f"<OUT_DIR:{out_dir['package']}>/{out_dir['rest']}"
    rust_src = RUST_SRC.search(path)
    return f"<rust-src>/{rust_src['rest']}" if rust_src else path


class Run:
    """The findings and compile errors of one clippy JSON run."""

    def __init__(self):
        self.findings = {}
        self.denied = set()
        self.compile_errors = set()
        self.has_error = False

    def counts(self):
        return {key: len(found) for key, found in self.findings.items()}

    def line_of(self, key, index):
        """The line of the `index`-th (0-based) finding of a key in line order."""
        return sorted(self.findings[key])[index][0]


def read_text(path):
    try:
        return Path(path).read_bytes().decode("utf-8")
    except (OSError, UnicodeDecodeError) as error:
        raise InputError(f"{path}: {error}") from error


def read_run(path):
    """Parse a cargo JSON stream. A finding is a warning or error with a lint code; several targets repeat it."""
    run = Run()
    for number, line in enumerate(read_text(path).splitlines(), 1):
        if not line.strip():
            continue
        try:
            item = json.loads(line)
        except ValueError as error:
            raise InputError(f"{path}:{number}: not a JSON line: {error}") from error
        if not isinstance(item, dict):
            raise InputError(f"{path}:{number}: not a JSON object")
        if item.get("reason") != "compiler-message":
            continue
        diagnostic = item.get("message")
        if not isinstance(diagnostic, dict):
            raise InputError(f"{path}:{number}: compiler-message without a message object")
        add_diagnostic(run, diagnostic)
    return run


def add_diagnostic(run, diagnostic):
    level = diagnostic.get("level")
    if level not in ("warning", "error"):
        return
    code = (diagnostic.get("code") or {}).get("code")
    text = diagnostic.get("message", "")
    spans = diagnostic.get("spans") or []
    primary = next((span for span in spans if span.get("is_primary")), spans[0] if spans else None)
    path = normalise_path(primary["file_name"].replace("\\", "/")) if primary else None
    place = (primary["line_start"], primary["column_start"]) if primary else (0, 0)
    is_lint = bool(code) and not RUSTC_ERROR.fullmatch(code)
    if is_lint:
        if path and ABSOLUTE.match(path):
            raise InputError(f"{code}: an absolute path names the machine, only OUT_DIR and toolchain paths are "
                             f"normalised: {path}:{place[0]}")
        run.findings.setdefault((code, path or NO_SPAN), set()).add((*place, text))
        if level == "error":
            run.denied.add((code, path or NO_SPAN))
            run.has_error = True
    elif level == "error" and not (primary is None and text.startswith(EPILOGUE)):
        run.compile_errors.add((path, place[0], text))
        run.has_error = True


def read_baseline(path):
    return parse_baseline(read_text(path), path)


def parse_baseline(text, path):
    """Parse the baseline strictly: the header, three fields, a positive count, rows sorted and unique."""
    if not text.endswith("\n") or "\r" in text:
        raise InputError(f"{path}: needs LF line ends and a final newline")
    lines = text.split("\n")[:-1]
    if lines[0] != HEADER:
        raise InputError(f"{path}: the first line must be the header {HEADER!r}")
    rows = {}
    previous = None
    for number, line in enumerate(lines[1:], 2):
        fields = line.split("\t")
        if len(fields) != 3 or not fields[0] or not fields[1] or not COUNT.fullmatch(fields[2]):
            raise InputError(f"{path}:{number}: a row is lint, path and a positive count, tab separated")
        if ABSOLUTE.match(fields[1]):
            raise InputError(f"{path}:{number}: the path of a row is relative or a placeholder, never absolute")
        key = (fields[0], fields[1])
        if key == previous:
            raise InputError(f"{path}:{number}: duplicate row {key[0]} {key[1]}")
        if previous is not None and key < previous:
            raise InputError(f"{path}:{number}: rows are not sorted")
        rows[key] = int(fields[2])
        previous = key
    return rows


def escape_data(text):
    return text.replace("%", "%25").replace("\r", "%0D").replace("\n", "%0A")


def escape_property(text):
    return escape_data(text).replace(":", "%3A").replace(",", "%2C")


def error_annotation(path, line, text):
    """A workflow error command; with a path it marks that file and line."""
    where = f" file={escape_property(path)},line={line}" if path else ""
    return f"::error{where}::{escape_data(text)}"


def read_base_rev(rev):
    """The baseline committed at `rev` (a 40 digit lowercase hex commit id), None when that commit has none.

    A rev git cannot resolve is an error: it is not the same as a commit without a baseline.
    """
    if not REV.fullmatch(rev):
        raise InputError(f"--base-rev {rev!r} is not a 40 digit lowercase hex commit id")
    with tempfile.TemporaryDirectory() as home:
        git = functools.partial(gitiso.read, Path.cwd(), home=Path(home), capture_output=True, check=False)
        try:
            if git(["rev-parse", "--verify", "--quiet", f"{rev}^{{commit}}"]).returncode != 0:
                raise InputError(f"--base-rev {rev}: git cannot resolve it to a commit")
            listed = git(["ls-tree", "--name-only", rev, "--", BASE_BASELINE])
            if listed.returncode != 0:
                raise InputError(
                    f"--base-rev {rev}: git ls-tree failed: {listed.stderr.decode('utf-8', 'replace').strip()}")
            if not listed.stdout.strip():
                return None
            label = f"{rev}:{BASE_BASELINE}"
            shown = git(["show", label])
        except OSError as error:
            raise InputError(f"cannot run git: {error}") from error
    if shown.returncode != 0:
        raise InputError(f"{label}: git show failed: {shown.stderr.decode('utf-8', 'replace').strip()}")
    try:
        return parse_baseline(shown.stdout.decode("utf-8"), label)
    except UnicodeDecodeError as error:
        raise InputError(f"{label}: {error}") from error


def run_cargo(command, messages):
    """Start `command` (an argv list, no shell) with its stdout in the file `messages`.

    Its stderr goes to ours as it arrives. Returns the exit status and the last TAIL_LINES lines of that stderr.
    """
    tail = collections.deque(maxlen=TAIL_LINES)
    try:
        sink = Path(messages).open("wb")
    except OSError as error:
        raise InputError(f"cannot open {messages!r} for cargo's messages: {error}") from error
    try:
        with sink, subprocess.Popen(command, stdout=sink, stderr=subprocess.PIPE) as process:
            for raw in process.stderr:
                sys.stderr.buffer.write(raw)
                sys.stderr.buffer.flush()
                tail.append(raw)
    except OSError as error:
        raise InputError(f"cannot run {command[0]!r}: {error}") from error
    return process.returncode, [raw.decode("utf-8", "replace").rstrip("\r\n")[:TAIL_LINE_LIMIT] for raw in tail]


def tail_lines(tail):
    """The stderr tail as a log group the runner does not parse: stop-commands with a token the stderr cannot know."""
    token = secrets.token_hex(16)
    return [f"::group::cargo's stderr, last {TAIL_LINES} lines", f"::stop-commands::{token}", *(tail or [NO_STDERR]),
            f"::{token}::", "::endgroup::"]


def compile_error_lines(run):
    errors = sorted(run.compile_errors, key=lambda error: (error[0] or "", error[1], error[2]))
    return [error_annotation(path, line, f"compile error: {text}") for path, line, text in errors]


def check(baseline, run, base, status, tail=None):
    """The workflow commands for a run against the baseline, and whether the gate fails.

    `tail` is the stderr tail of a cargo the gate started: shown when cargo failed without a compiler message.
    """
    head = run.counts()
    out = compile_error_lines(run)
    for key in sorted(head):
        allowed = baseline.get(key, 0)
        if head[key] > allowed:
            lint, path = key
            where = "" if path == NO_SPAN else f" in {path}"
            text = f"{lint}{where}: {head[key]} findings, baseline {allowed}"
            out.append(error_annotation(None if path == NO_SPAN else path, run.line_of(key, allowed), text))
    if status != 0 and not run.has_error:
        out.append(f"::error::cargo exited {status} and printed no error message")
        if tail is not None:
            out.extend(tail_lines(tail))
    failed = bool(out)
    for key in sorted(baseline):
        if head.get(key, 0) < baseline[key]:
            stale = f"{key[0]} {key[1]} is {head.get(key, 0)}, baseline {baseline[key]}"
            out.append(f"::notice::clippy baseline row is stale: {stale}")
    for key in sorted(baseline):
        if base is not None and baseline[key] > base.get(key, 0):
            out.append(f"::warning::clippy baseline grew {key[0]} {key[1]}")
    return out, failed


def summary_table(baseline, run):
    head = run.counts()
    rows = "".join(f"| {lint} | {path} | {head.get((lint, path), 0)} | {baseline.get((lint, path), 0)} |\n"
                   for lint, path in sorted(set(head) | set(baseline)))
    return f"\n### Clippy findings against the baseline\n\n| lint | path | head | baseline |\n|---|---|---|---|\n{rows}"


def report(baseline, run, base, status, tail, summary_path):
    out, failed = check(baseline, run, base, status, tail)
    if summary_path:
        with Path(summary_path).open("a", encoding="utf-8", newline="") as summary:
            summary.write(summary_table(baseline, run))
    for line in out:
        print(line)
    return 1 if failed else 0


def run_check(args):
    baseline = read_baseline(args.baseline)
    base = read_baseline(args.base_baseline) if args.base_baseline and Path(args.base_baseline).exists() else None
    run = read_run(args.messages)
    try:
        status = int(args.cargo_status)
    except ValueError as error:
        raise InputError(f"--cargo-status {args.cargo_status!r} is not a number") from error
    return report(baseline, run, base, status, None, args.summary)


def run_gate_cargo(args):
    command = args.command[1:] if args.command[:1] == ["--"] else args.command
    if not command:
        raise InputError("run needs the cargo command after `--`")
    baseline = read_baseline(args.baseline)
    base = read_base_rev(args.base_rev) if args.base_rev else None
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    with tempfile.TemporaryDirectory() as scratch:
        messages = args.messages_out or str(Path(scratch) / "messages.json")
        status, tail = run_cargo(command, messages)
        return report(baseline, read_run(messages), base, status, tail, args.summary)


def run_write(args):
    counts = {}
    for path in args.messages:
        run = read_run(path)
        problems = compile_error_lines(run) + [
            error_annotation(file, run.line_of((lint, file), 0), f"deny-level lint is never baselined: {lint}")
            for lint, file in sorted(run.denied)
        ]
        if problems:
            print("\n".join(problems))
            return 1
        for key, count in run.counts().items():
            counts[key] = max(count, counts.get(key, 0))
    rows = "".join(f"{lint}\t{path}\t{count}\n" for (lint, path), count in sorted(counts.items()))
    Path(args.output).write_text(f"{HEADER}\n{rows}", encoding="utf-8", newline="")
    return 0


def parser():
    top = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    commands = top.add_subparsers(dest="command", required=True)
    verify = commands.add_parser("check", help="fail on a count above the baseline or a compile error")
    verify.add_argument("--baseline", required=True)
    verify.add_argument("--messages", required=True)
    verify.add_argument("--base-baseline")
    verify.add_argument("--cargo-status", required=True)
    verify.add_argument("--summary")
    verify.set_defaults(run=run_check)
    launch = commands.add_parser("run", help="run the cargo command after `--`, then check it like `check`")
    launch.add_argument("--baseline", required=True)
    launch.add_argument("--messages-out", help="keep cargo's JSON stream in this file")
    launch.add_argument("--base-rev", help="the commit whose baseline is the base (40 hex digits)")
    launch.add_argument("--summary")
    launch.add_argument("command", nargs=argparse.REMAINDER, help="`--` and the cargo command")
    launch.set_defaults(run=run_gate_cargo)
    record = commands.add_parser("write", help="record the baseline from JSON runs")
    record.add_argument("--messages", required=True, nargs="+")
    record.add_argument("--output", required=True)
    record.set_defaults(run=run_write)
    return top


def main(argv=None):
    args = parser().parse_args(argv)
    try:
        return args.run(args)
    except InputError as error:
        print(f"clippy_gate: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
