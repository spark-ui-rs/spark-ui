"""Every file a CI gate reads is LF with a final newline in every checkout (ADR-0033, GWT-2).

A gate input is a tracked `.tsv`, `.toml` or `.txt` file under `scripts/ci/`, `scripts/licence_public/` or `.github/`,
bar test data (`tests/`, `fixtures/`). Git's `text=auto` checks such a file out as CRLF on Windows, where the gates that
reject a CR (`clippy_gate.read_baseline`) then fail; `.gitattributes` must pin `eol=lf` for each one.
"""

import re
import tempfile
import unittest
from pathlib import Path, PurePosixPath
from typing import NamedTuple

import gitiso
import testsupport

ROOT = Path(__file__).resolve().parents[2]
GATE_DIRECTORIES = ("scripts/ci/", "scripts/licence_public/", ".github/")
GATE_EXTENSIONS = (".tsv", ".toml", ".txt")
TEST_DATA_DIRECTORIES = frozenset({"tests", "fixtures"})
PINNED = "eol=lf"
VERBATIM = "-text"
BYTE_COMPARED_EXTENSIONS = (".xaml", ".xamlmeta", ".ts", ".html", ".js")
EOL_ENTRY = re.compile(r"i/(?P<index>\S*)\s+w/(?P<work>\S*)\s+attr/(?P<attrs>[^\t]*?)\s*\t(?P<path>.+)")
NO_INPUT = "no gate input found: the selection is broken"


class Tracked(NamedTuple):
    path: str
    attributes: str


def tracked(root: Path, home: Path) -> list[Tracked]:
    """Every tracked file with the attributes git applies to it, read without writing to the repository."""
    done = gitiso.read(root, ["ls-files", "--eol", "-z"], home, check=True, capture_output=True, text=True)
    entries = []
    for record in filter(None, done.stdout.split("\0")):
        entry = EOL_ENTRY.fullmatch(record)
        assert entry, f"unreadable `git ls-files --eol` record: {record!r}"
        entries.append(Tracked(entry["path"], entry["attrs"]))
    return entries


def is_gate_input(path: str) -> bool:
    parts = PurePosixPath(path).parts
    in_gate_directory = path.startswith(GATE_DIRECTORIES) and path.endswith(GATE_EXTENSIONS)
    return in_gate_directory and not TEST_DATA_DIRECTORIES & set(parts)


def problems(root: Path, home: Path) -> list[str]:
    """One line per gate input that is not pinned to LF, holds a CR or lacks a final newline."""
    inputs = [entry for entry in tracked(root, home) if is_gate_input(entry.path)]
    if not inputs:
        return [NO_INPUT]
    found = []
    for entry in inputs:
        if PINNED not in entry.attributes.split():
            found.append(f"{entry.path}: .gitattributes does not pin {PINNED}")
        data = (root / entry.path).read_bytes()
        if b"\r" in data:
            found.append(f"{entry.path}: has CR line ends")
        if not data.endswith(b"\n"):
            found.append(f"{entry.path}: has no final newline")
    return found


class GateInputs(unittest.TestCase):
    def test_every_gate_input_is_lf_with_final_newline(self):
        with tempfile.TemporaryDirectory() as home:
            self.assertEqual([], problems(ROOT, Path(home)))

    def test_the_clippy_baseline_is_a_gate_input(self):
        with tempfile.TemporaryDirectory() as home:
            paths = {entry.path for entry in tracked(ROOT, Path(home)) if is_gate_input(entry.path)}
        self.assertIn("scripts/ci/clippy-baseline.tsv", paths)

    def test_the_sources_that_tests_compare_byte_for_byte_are_pinned_to_lf(self):
        """The compiled XAML and the designer web page are checked against digests of their sources (Windows leg).

        Every tracked file of those kinds is pinned, wherever it lies. The one exemption is a file marked `-text`:
        git converts no line ends of it, so the bytes of its checkout are the committed bytes on every host (the
        verbatim copies of other projects under components/*/reference/). A path filter is no exemption.
        """
        with tempfile.TemporaryDirectory() as home:
            unpinned = [
                entry.path
                for entry in tracked(ROOT, Path(home))
                if entry.path.endswith(BYTE_COMPARED_EXTENSIONS)
                and PINNED not in entry.attributes.split()
                and VERBATIM not in entry.attributes.split()
            ]
        self.assertEqual([], unpinned)


class Fixture(unittest.TestCase):
    """A temporary repository whose files are written as given bytes, so a CRLF stays CRLF on every host."""

    def setUp(self):
        manager = testsupport.temp_git_repo({"README": "seed\n"})
        self.repo = manager.__enter__()
        self.addCleanup(manager.__exit__, None, None, None)

    def add(self, files: dict[str, bytes]):
        for name, data in files.items():
            target = self.repo.dir / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
        self.repo.git("add", "-A")

    def problems(self) -> list[str]:
        return problems(self.repo.dir, self.repo.home)


class Selection(Fixture):
    def test_a_gate_input_is_found_by_directory_and_extension(self):
        self.add({".gitattributes": b"*.tsv text eol=lf\n", "scripts/ci/a.tsv": b"x\n"})
        self.assertEqual([], self.problems())

    def test_test_data_and_other_directories_are_not_gate_inputs(self):
        self.add({
            ".gitattributes": b"*.tsv text eol=lf\n",
            "scripts/ci/d.tsv": b"x\n",
            "scripts/ci/tests/a.tsv": b"x\r\n",
            "scripts/ci/fixtures/b.txt": b"x\r\n",
            "docs/c.txt": b"x\r\n",
        })
        self.assertEqual([], self.problems())

    def test_no_gate_input_is_an_error_not_a_pass(self):
        self.add({"docs/c": b"x\n"})
        self.assertEqual([NO_INPUT], self.problems())


class LineEnds(Fixture):
    def test_an_lf_file_with_a_final_newline_and_a_pinned_attribute_passes(self):
        self.add({".gitattributes": b"*.toml text eol=lf\n", ".github/maintainers.toml": b"a = 1\n"})
        self.assertEqual([], self.problems())

    def test_a_cr_is_reported(self):
        self.add({".gitattributes": b"*.toml text eol=lf\n", ".github/maintainers.toml": b"a = 1\r\n"})
        self.assertEqual([".github/maintainers.toml: has CR line ends"], self.problems())

    def test_a_missing_final_newline_is_reported(self):
        self.add({".gitattributes": b"*.txt text eol=lf\n", "scripts/ci/list.txt": b"a"})
        self.assertEqual(["scripts/ci/list.txt: has no final newline"], self.problems())

    def test_an_unpinned_attribute_is_reported(self):
        self.add({".gitattributes": b"* text=auto\n", "scripts/ci/list.txt": b"a\n"})
        self.assertEqual([f"scripts/ci/list.txt: .gitattributes does not pin {PINNED}"], self.problems())


if __name__ == "__main__":
    unittest.main()
