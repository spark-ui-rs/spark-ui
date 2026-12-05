"""Tests of maintainers.py, the one parser of .github/maintainers.toml (ADR-0023; T-000009 SC-2, GWT-1)."""

from __future__ import annotations

import contextlib
import io
import re
import tempfile
import unittest
from pathlib import Path

import gitiso
import maintainers

ROOT = Path(__file__).resolve().parents[2]
RECORD_PATH = ".github/maintainers.toml"
FINDING = re.compile(r"^.+:\d+ — .+ → .+$")

VALID = '# a comment\nowner = "octo-owner"\nmaintainers = ["octo-owner"]\n'


def git(repo: Path, *args: str) -> None:
    gitiso.run(repo, list(args), repo.parent / "home", check=True, capture_output=True)


def commit_record(repo: Path, text: str) -> None:
    git(repo, "init", "-q", "-b", "main")
    git(repo, "config", "user.email", "t@example.invalid")
    git(repo, "config", "user.name", "t")
    (repo / ".github").mkdir()
    (repo / RECORD_PATH).write_text(text)
    git(repo, "add", ".")
    git(repo, "commit", "-q", "-m", "record")


def run_cli(*argv: str) -> tuple[int, str]:
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        code = maintainers.main(list(argv))
    return code, out.getvalue()


class LoadsTest(unittest.TestCase):
    """SC-2: every rule of the closed format, each failing closed."""

    def test_sc2_reads_the_closed_format(self):
        text = '\n# c\nowner = "octo-owner"   # trailing\nmaintainers = [ "octo-owner" , "octo-two" ]\n'
        record = maintainers.loads(text, "rec")
        self.assertEqual(record, maintainers.Maintainers("octo-owner", ("octo-owner", "octo-two")))

    def test_sc2_compares_logins_case_folded(self):
        record = maintainers.loads('owner = "Octo-Owner"\nmaintainers = ["octo-owner"]\n', "rec")
        self.assertEqual(record.owner, "Octo-Owner")

    def test_sc2_each_violation_is_refused_with_a_finding(self):
        cases = {
            "unknown key": 'owner = "a"\nmaintainers = ["a"]\nextra = "x"\n',
            "bot key": 'owner = "a"\nmaintainers = ["a"]\nbot = "b"\n',
            "duplicate key": 'owner = "a"\nowner = "a"\nmaintainers = ["a"]\n',
            "missing owner": 'maintainers = ["a"]\n',
            "missing maintainers": 'owner = "a"\n',
            "empty array": 'owner = "a"\nmaintainers = []\n',
            "table header": '[maintainers]\nowner = "a"\nmaintainers = ["a"]\n',
            "non-string owner": 'owner = 3\nmaintainers = ["a"]\n',
            "non-string entry": 'owner = "a"\nmaintainers = ["a", 4]\n',
            "multi-line array": 'owner = "a"\nmaintainers = [\n"a"\n]\n',
            "login starts with a hyphen": 'owner = "-a"\nmaintainers = ["-a"]\n',
            "login of 40 characters": 'owner = "%s"\nmaintainers = ["%s"]\n' % ("a" * 40, "a" * 40),
            "login with an underscore": 'owner = "a_b"\nmaintainers = ["a_b"]\n',
            "owner not listed": 'owner = "a"\nmaintainers = ["b"]\n',
            "duplicate login": 'owner = "a"\nmaintainers = ["a", "A"]\n',
            "no equals sign": 'owner "a"\nmaintainers = ["a"]\n',
            "unterminated string": 'owner = "a\nmaintainers = ["a"]\n',
            "empty text": "",
        }
        for name, text in cases.items():
            with self.subTest(name):
                with self.assertRaises(maintainers.MaintainersError) as caught:
                    maintainers.loads(text, "rec")
                self.assertRegex(str(caught.exception), FINDING)

    def test_sc2_a_finding_names_its_line(self):
        with self.assertRaises(maintainers.MaintainersError) as caught:
            maintainers.loads('owner = "a"\nmaintainers = ["a"]\nbot = "b"\n', "rec")
        self.assertTrue(str(caught.exception).startswith("rec:3 — "))


class LoadFilesTest(unittest.TestCase):
    """SC-2: `load` and `load_rev` read the record from a path and from a git revision."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        environ = contextlib.ExitStack()
        self.addCleanup(environ.close)
        environ.enter_context(gitiso.clean_environ(Path(self.tmp.name) / "home"))
        self.repo = Path(self.tmp.name) / "repo"
        self.repo.mkdir()
        commit_record(self.repo, VALID)

    def test_sc2_load_reads_a_path(self):
        record = maintainers.load(self.repo / RECORD_PATH)
        self.assertEqual(record.owner, "octo-owner")

    def test_sc2_load_of_a_missing_path_is_a_finding(self):
        with self.assertRaises(maintainers.MaintainersError) as caught:
            maintainers.load(self.repo / "absent.toml")
        self.assertRegex(str(caught.exception), FINDING)

    def test_sc2_load_rev_reads_the_committed_blob_not_the_working_tree(self):
        (self.repo / RECORD_PATH).write_text('owner = "a"\nmaintainers = ["a"]\nbot = "b"\n')
        record = maintainers.load_rev("HEAD", self.repo)
        self.assertEqual(record.maintainers, ("octo-owner",))

    def test_sc2_load_rev_refuses_a_revision_that_could_be_an_option(self):
        for rev in ("--output=x", "-x", "a b", "", "HEAD;ls", "a:b"):
            with self.subTest(rev):
                with self.assertRaises(maintainers.MaintainersError):
                    maintainers.load_rev(rev, self.repo)

    def test_rev_source_refuses_a_bad_revision(self):
        self.assertEqual(maintainers.rev_source("origin/main"), f"origin/main:{RECORD_PATH}")
        for rev in ("--output=x", "-x", "a b", "", "HEAD;ls", "a:b"):
            with self.subTest(rev):
                with self.assertRaises(maintainers.MaintainersError):
                    maintainers.rev_source(rev)

    def test_sc2_load_rev_of_an_unknown_revision_is_a_finding(self):
        with self.assertRaises(maintainers.MaintainersError) as caught:
            maintainers.load_rev("no-such-rev", self.repo)
        self.assertRegex(str(caught.exception), FINDING)


class CheckCliTest(unittest.TestCase):
    """SC-2: `check` prints the record or the finding."""

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.path = Path(self.tmp.name) / "m.toml"

    def test_sc2_check_prints_owner_and_count(self):
        self.path.write_text(VALID)
        self.assertEqual(run_cli("check", "--path", str(self.path)), (0, "owner=octo-owner maintainers=1\n"))

    def test_sc2_check_prints_the_finding_and_exits_1(self):
        self.path.write_text('owner = "a"\nmaintainers = ["a"]\nbot = "b"\n')
        code, out = run_cli("check", "--path", str(self.path))
        self.assertEqual(code, 1)
        self.assertRegex(out.strip(), FINDING)

    def test_sc2_check_rev_reads_a_revision(self):
        repo = Path(self.tmp.name) / "r"
        repo.mkdir()
        commit_record(repo, VALID)
        with gitiso.clean_environ(Path(self.tmp.name) / "home"):
            code, out = run_cli("check", "--rev", "HEAD", "--repo", str(repo))
        self.assertEqual((code, out), (0, "owner=octo-owner maintainers=1\n"))


class RepoFileTest(unittest.TestCase):
    """GWT-1 (AC1): the repository's own record, through the real parser."""

    def test_repo_file_names_the_owner_as_only_maintainer(self):
        text = (ROOT / RECORD_PATH).read_text()
        record = maintainers.load(ROOT / RECORD_PATH)
        self.assertEqual(record.maintainers, (record.owner,))
        self.assertIsNone(re.search(r"^\s*bot\b", text, re.MULTILINE))


if __name__ == "__main__":
    unittest.main()
