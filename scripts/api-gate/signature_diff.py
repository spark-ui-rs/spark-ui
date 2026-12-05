#!/usr/bin/env python3
"""The light pre-push check of the public signatures (ADR-0005 r8 item 4; T-000014 r9 item 3).

    signature_diff.py <base> <head>                  print the changed lines that may change a public signature;
                                                     exit 1 when there is one, 0 when there is none
    signature_diff.py --changed-libs <base> <head>   print the library packages the range touches, comma-separated
                                                     (the input of `semver_checks.py --packages`)

`base` and `head` are full commit ids; anything else, an unknown commit or a failing git is exit 2, never 0.

It reads the diff, builds nothing and needs only `git` and `cargo metadata --no-deps` (the compiled check is
`semver_checks.py`, run by the `api-signature` job of ci.yml). A candidate is a changed or removed line of a library
source file (every cfg; no test file, no bin, example or test target) that is:

  - a line that starts with an unrestricted `pub` (`pub(crate)`, `pub(super)` and `pub(in ..)` do not count): an item,
    a field, a `pub use`;
  - a line of a declaration that starts with `pub` or is an `impl<..>` / `impl .. for ..` header, up to its `{` or `;`;
  - a `where` line;
  - a line inside a `pub` struct, enum, union or trait, outside the body of a fn (a field, a variant, a trait method).

Comments, doc comments and the contents of strings are blanked before the lines are read, so a hunk of them passes.
The reading is by lines and braces, not by a parser: it may flag a line that is no signature (the agent classifies each
one in the round's LOCAL-CI row) and the compiled check backs it. A `.rs` file that is binary is a candidate.

Each candidate prints as `path:line: <-|+> text`: the line of the base for a removed line, of the head for an added one.
"""

import json
import os
import re
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

COMMIT = re.compile(r"[0-9a-f]{40}")
TEST_FILE = re.compile(r"(?:^|/)(?:tests?|[^/]*_tests?)\.rs$|(?:^|/)tests/")
HUNK = re.compile(rb"^@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", re.M)
BINARY = re.compile(rb"^Binary files ", re.M)
RAW_STRING = re.compile(r'b?r(#*)"')
CHAR = re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[0-9a-fA-F_]+\}|.)|[^\\'\n])'")
PUB = re.compile(r"pub(?!\w)(?!\s*\()")
PUB_TYPE = re.compile(r"pub(?!\w)(?!\s*\()\s+(?:unsafe\s+|auto\s+)*(?:struct|enum|union|trait)\b")
IMPL = re.compile(r"(?:unsafe\s+)?impl\b")
IMPL_GENERIC = re.compile(r"(?:unsafe\s+)?impl\s*<")
FOR = re.compile(r"\bfor\b")
FN = re.compile(r"\bfn\b")
WHERE = re.compile(r"where\b")
MOD_DECL = re.compile(r"^\s*(?:#\[[^\]]*\]\s*)*((?:pub\b(?:\s*\([^)]*\))?\s+)?)mod\s+(\w+)\s*;", re.M)


class Failure(Exception):
    """A usage error or a git or cargo that failed: exit 2."""


def git(*args):
    done = subprocess.run(["git", "--no-pager", *args], cwd=ROOT, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if done.returncode != 0:
        raise Failure(f"git {args[0]} failed: {done.stderr.decode(errors='replace').strip()}")
    return done.stdout


def check_commit(rev):
    if not COMMIT.fullmatch(rev):
        raise Failure(f"{rev!r} is not a full commit id")
    git("cat-file", "-e", rev + "^{commit}")


def changes(base, head):
    """The files of the range: (old path, new path); old is None for an added file, new for a deleted one."""
    tokens = git("diff", "--raw", "-z", "-M", "--no-abbrev", "--no-ext-diff", "--no-textconv", base, head).split(b"\0")
    files, at = [], 0
    while at + 1 < len(tokens):
        status = tokens[at].split()[-1].decode()
        if status[0] in "RC":
            files.append((os.fsdecode(tokens[at + 1]), os.fsdecode(tokens[at + 2])))
            at += 3
        else:
            path = os.fsdecode(tokens[at + 1])
            files.append((None if status[0] == "A" else path, None if status[0] == "D" else path))
            at += 2
    return files


class Layout:
    """The library source folders and the other targets of the workspace, from `cargo metadata --no-deps`."""

    def __init__(self):
        done = subprocess.run(["cargo", "metadata", "--format-version", "1", "--no-deps"], cwd=ROOT,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE)
        if done.returncode != 0:
            raise Failure(f"cargo metadata failed: {done.stderr.decode(errors='replace').strip()}")
        top = os.path.realpath(ROOT)

        def relative(path):
            return os.path.relpath(os.path.realpath(path), top)

        self.libraries, self.roots, self.manifests, self.other_files, other_dirs = [], {}, {}, set(), set()
        for package in json.loads(done.stdout)["packages"]:
            self.manifests[relative(package["manifest_path"])] = package["name"]
            for target in package["targets"]:
                source = relative(target["src_path"])
                if {"lib", "rlib", "proc-macro"} & set(target["kind"]):
                    self.libraries.append((os.path.dirname(source) + "/", package["name"]))
                    self.roots[package["name"]] = source
                else:
                    self.other_files.add(source)
                    other_dirs.add(os.path.dirname(source) + "/")
        self.other_dirs = other_dirs - {folder for folder, _ in self.libraries}

    def package(self, path):
        """The package whose library source file `path` is, or None (no test file, no other target)."""
        if path is None or not path.endswith(".rs") or TEST_FILE.search(path) or path in self.other_files:
            return None
        if any(path.startswith(folder) for folder in self.other_dirs):
            return None
        inside = [(folder, name) for folder, name in self.libraries if path.startswith(folder)]
        return max(inside, key=lambda entry: len(entry[0]))[1] if inside else None

    def touched(self, old, new):
        """The package a changed file belongs to: its library source or its manifest."""
        for path in (old, new):
            if path in self.manifests:
                return self.manifests[path]
            if name := self.package(path):
                return name
        return None


def blank(text):
    """`text` with comments, strings and char literals replaced by spaces; the line breaks stay."""
    out, at, size = list(text), 0, len(text)

    def wipe(start, end):
        for position in range(start, end):
            if out[position] != "\n":
                out[position] = " "

    while at < size:
        two = text[at : at + 2]
        word_start = not (at and (text[at - 1].isalnum() or text[at - 1] == "_"))
        raw = RAW_STRING.match(text, at) if text[at] in "rb" and word_start else None
        if two == "//":
            end = text.find("\n", at)
            end = size if end < 0 else end
        elif two == "/*":
            depth, end = 1, at + 2
            while end < size and depth:
                if text.startswith("/*", end):
                    depth, end = depth + 1, end + 2
                elif text.startswith("*/", end):
                    depth, end = depth - 1, end + 2
                else:
                    end += 1
        elif raw:
            close = text.find('"' + raw.group(1), raw.end())
            end = size if close < 0 else close + 1 + len(raw.group(1))
        elif text[at] == '"':
            end = at + 1
            while end < size and text[end] != '"':
                end += 2 if text[end] == "\\" else 1
            end = min(end + 1, size)
        elif text[at] == "'" and (char := CHAR.match(text, at)):
            end = char.end()
        else:
            at += 1
            continue
        wipe(at, end)
        at = end
    return "".join(out)


def head_offset(statement):
    """The index in `statement` where its declaration starts: after its attributes and the white space."""
    at = 0
    while True:
        while at < len(statement) and statement[at].isspace():
            at += 1
        if not statement.startswith(("#[", "#!["), at):
            return at
        depth, end = 0, at
        while end < len(statement):
            depth += {"[": 1, "]": -1}.get(statement[end], 0)
            end += 1
            if depth == 0 and statement[end - 1] == "]":
                break
        at = end


def is_declaration_of_the_api(head):
    return bool(PUB.match(head)) or bool(IMPL.match(head) and (IMPL_GENERIC.match(head) or FOR.search(head)))


def block_kind(head):
    if PUB_TYPE.match(head):
        return "pub-type"
    return "fn" if FN.search(head) else "other"


def flagged_lines(text):
    """The 1-based numbers of the lines of `text` that may be part of a public signature."""
    lines = blank(text).split("\n")
    flags, stack = set(), []
    statement, start = "", 0
    for number, line in enumerate(lines, 1):
        for kind in reversed(stack):
            if kind != "other":
                if kind == "pub-type":
                    flags.add(number)
                break
        core = line[head_offset(line) :]
        if PUB.match(core) or WHERE.match(core):
            flags.add(number)
        for char in line + "\n":
            if char in "{};":
                offset = head_offset(statement)
                head = statement[offset:].strip()
                if is_declaration_of_the_api(head):
                    first = start + statement[:offset].count("\n")
                    flags.update(range(first, number + 1))
                if char == "{":
                    stack.append(block_kind(head))
                elif char == "}" and stack:
                    stack.pop()
                statement = ""
            elif statement or not char.isspace():
                if not statement:
                    start = number
                statement += char
    return flags


def mod_files(path, declared):
    """The files `mod <declared>;` in the file `path` can name: `<dir>/<declared>.rs` and `<dir>/<declared>/mod.rs`."""
    folder, name = os.path.split(path)
    base = folder if name in ("lib.rs", "main.rs", "mod.rs") else os.path.join(folder, os.path.splitext(name)[0])
    return [os.path.join(base, declared + ".rs"), os.path.join(base, declared, "mod.rs")]


def reach(rev, root, target):
    """How `target` is reached from the library root file `root` at `rev` by `mod name;` declarations: (the module
    names, the first declaration that is not an unrestricted `pub` as (file, line) or None); None when none reaches it."""
    seen, queue = {root}, [(root, [], None)]
    while queue:
        path, names, private = queue.pop(0)
        if path == target:
            return names, private
        try:
            text = blank("\n".join(side(rev, path)))
        except Failure:
            continue
        for match in MOD_DECL.finditer(text):
            visibility, name = match.groups()
            line = text.count("\n", 0, match.start(2)) + 1
            hidden = private or (None if PUB.match(visibility) else (path, line))
            for found in mod_files(path, name):
                if found not in seen:
                    seen.add(found)
                    queue.append((found, names + [name], hidden))
    return None


def reach_lines(rev, root, crate, path):
    """The `reach:` hints of a candidate in `path` at `rev`: its module path, and the private `mod` above it, if any."""
    found = reach(rev, root, path)
    if found is None:
        return [f"reach: {crate}::? (no mod declaration reaches this file)"]
    names, private = found
    lines = ["reach: " + "::".join([crate, *names])]
    if private:
        lines.append(f"reach: private-mod {escaped(private[0])}:{private[1]}")
    return lines


def side(rev, path):
    return git("cat-file", "blob", f"{rev}:{path}").decode("utf-8", "replace").split("\n")


def file_candidates(base, head, old, new, layout):
    """The candidates of one file of the range: (path, line, sign, text, reach hints); line 0 when the file is binary."""
    pathspec = [f":(literal){path}" for path in dict.fromkeys(path for path in (old, new) if path)]
    shown = git("diff", "-U0", "-M", "--no-color", "--no-ext-diff", "--no-textconv", base, head, "--", *pathspec)
    path = new or old
    if BINARY.search(shown):
        return [(path, 0, "", "binary file changed", [])]
    removed, added = [], []
    for match in HUNK.finditer(shown):
        first_old, count_old, first_new, count_new = match.groups()
        removed += range(int(first_old), int(first_old) + (1 if count_old is None else int(count_old)))
        added += range(int(first_new), int(first_new) + (1 if count_new is None else int(count_new)))
    found = []
    for rev, name, numbers, sign in ((base, old, removed, "-"), (head, new, added, "+")):
        if not numbers:
            continue
        text = side(rev, name)
        flags = flagged_lines("\n".join(text))
        crate = layout.package(name)
        hints = reach_lines(rev, layout.roots[crate], crate, name) if flags.intersection(numbers) else []
        found += [(path, number, sign, text[number - 1].rstrip("\r"), hints) for number in numbers if number in flags]
    return found


def escaped(text, keep=""):
    return "".join(char if char.isprintable() or char in keep else ascii(char)[1:-1] for char in text)


def run(argv):
    changed_libs = argv[:1] == ["--changed-libs"]
    revs = argv[1:] if changed_libs else argv
    if len(revs) != 2:
        raise Failure("usage: signature_diff.py [--changed-libs] <base> <head>")
    base, head = revs
    for rev in revs:
        check_commit(rev)
    files = changes(base, head)
    if not files:
        return 0
    layout = Layout()
    if changed_libs:
        names = sorted({name for old, new in files if (name := layout.touched(old, new))})
        if names:
            print(",".join(names))
        return 0
    found = []
    for old, new in files:
        if layout.package(old) or layout.package(new):
            found += file_candidates(base, head, old, new, layout)
    for path, number, sign, text, hints in sorted(found, key=lambda item: (item[0], item[1], item[2] != "-")):
        print(f"{escaped(path)}:{number}: {sign} {escaped(text, keep=chr(9))}" if sign else
              f"{escaped(path)}:{number}: {text}")
        for hint in hints:
            print(f"{escaped(path)}:{number}: {hint}")
    return 1 if found else 0


def main(argv):
    try:
        return run(argv)
    except Failure as failure:
        print(f"signature_diff: {failure}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
