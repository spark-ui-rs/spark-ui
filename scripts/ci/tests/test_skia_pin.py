"""Tests of skia_pin.py: the SHA-256 pins of the prebuilt Skia archives (ADR-0005 § 7, § 13; T-000002 § 2b).

Pure functions over fixture trees, a fake `curl` on PATH and an environment without a token.
"""

from __future__ import annotations

import contextlib
import hashlib
import io
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import skia_pin

OWNER = "octo-owner"
OTHER = "octo-other"
LINUX = "x86_64-unknown-linux-gnu"
WINDOWS = "x86_64-pc-windows-msvc"
BODY = "the archive"
VCS = '{"git": {"sha1": "b7f043e0b1e2a850e702245de811f01df1f6b0ff", "dirty": true}, "path_in_vcs": "skia-bindings"}'
SHORT = "b7f043e0b1e2a850e702"
LINUX_KEY = f"{SHORT}-x86_64-unknown-linux-gnu-ganesh-gl-jpegd-jpege-pdf-vulkan"
WINDOWS_KEY = f"{SHORT}-x86_64-pc-windows-msvc-ganesh-gl-jpegd-jpege-pdf"
TREE = '''
spark-ui-skia v0.6.0
├── skia-safe feature "default"
│   ├── skia-safe feature "binary-cache"
│   │   └── skia-bindings feature "binary-cache"
│   ├── skia-safe feature "embed-icudtl"
│   │   └── skia-bindings feature "embed-icudtl"
│   └── skia-safe feature "pdf"
│       ├── skia-safe feature "jpeg"
│       │   ├── skia-bindings feature "jpeg"
│       │   │   ├── skia-bindings feature "jpeg-decode"
│       │   │   └── skia-bindings feature "jpeg-encode"
│       └── skia-bindings feature "pdf"
├── skia-safe feature "gl"
│   ├── skia-bindings feature "ganesh"
│   └── skia-bindings feature "gl"
{extra}
'''
LINUX_TREE = TREE.format(extra='└── skia-bindings feature "vulkan"')
WINDOWS_TREE = TREE.format(extra='├── skia-bindings feature "embed-freetype"\n└── skia-bindings feature "freetype-woff2"')
DIGEST = hashlib.sha256(BODY.encode()).hexdigest()


def pins(archives: dict[str, tuple[str, str]], recorded_by: str = OWNER, confirmed_by: str = OWNER) -> str:
    """A pin file; archives maps target -> (key, sha256)."""
    rows = "".join(
        f'\n[[archive]]\ntarget = "{target}"\nkey = "{key}"\nsha256 = "{digest}"\nrecorded = "2026-11-25"\n'
        f'recorded_by = "{recorded_by}"\nconfirmed_by = "{confirmed_by}"\n'
        for target, (key, digest) in archives.items())
    return f'tag = "0.153.3"\n{rows}'


def write(path: Path, text: str) -> Path:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(text, encoding="utf-8")
    return path


def tree(root: Path, pin_text: str | None, owner: str = OWNER) -> Path:
    """A fixture repository: the maintainers file, the pin file and the vendored binding's vcs info."""
    write(root / ".github/maintainers.toml", f'owner = "{owner}"\nmaintainers = ["{owner}"]\n')
    write(root / "external/rust-skia-bindings/.cargo_vcs_info.json", VCS)
    write(root / "external/rust-skia-bindings/Cargo.toml", '[package]\nname = "skia-bindings"\nversion = "0.153.3"\n')
    if pin_text is not None:
        write(root / "scripts/ci/skia-binaries.toml", pin_text)
    return root


def fake_tree(text: str):
    return lambda target, root: text


class Fixture(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        self.bin = self.dir / "bin"
        self.bin.mkdir()
        self.calls = self.dir / "curl.log"
        curl = self.bin / "curl"
        curl.write_text('#!/bin/sh\necho "$@" >> "$FAKE_CURL_LOG"\n'
                        'while [ $# -gt 0 ]; do [ "$1" = "-o" ] && out="$2"; shift; done\n'
                        '[ -n "$FAKE_CURL_FAIL" ] && exit 22\nprintf %s "$FAKE_CURL_BODY" > "$out"\n')
        curl.chmod(curl.stat().st_mode | stat.S_IEXEC)
        env = {"PATH": f"{self.bin}:{os.environ['PATH']}", "FAKE_CURL_LOG": str(self.calls),
               "FAKE_CURL_BODY": BODY, "HOME": self.tmp.name}
        patcher = mock.patch.dict(os.environ, env, clear=True)
        patcher.start()
        self.addCleanup(patcher.stop)

    def downloads(self) -> int:
        return len(self.calls.read_text().splitlines()) if self.calls.exists() else 0


class KeyTests(unittest.TestCase):
    def test_key_of_linux_is_the_published_name(self):
        self.assertEqual(skia_pin.key_from_tree(LINUX_TREE, SHORT, LINUX), LINUX_KEY)

    def test_key_drops_freetype_features_where_the_platform_has_none(self):
        self.assertEqual(skia_pin.key_from_tree(WINDOWS_TREE, SHORT, WINDOWS), WINDOWS_KEY)

    def test_key_of_a_static_crt_ends_in_static(self):
        key = skia_pin.key_from_tree(WINDOWS_TREE, SHORT, WINDOWS, crt_static=True)
        self.assertTrue(key.endswith("-pdf-static"), key)

    def test_unknown_feature_name_is_an_error(self):
        with self.assertRaises(skia_pin.PinError):
            skia_pin.key_from_tree('skia-bindings feature "no-such-feature"', SHORT, LINUX)

    def test_url_is_a_constant_template(self):
        self.assertEqual(skia_pin.url("0.153.3", "k-1"),
                         "https://github.com/rust-skia/skia-binaries/releases/download/0.153.3/skia-binaries-k-1.tar.gz")
        with self.assertRaises(skia_pin.PinError):
            skia_pin.url("0.153.3", "../evil")


class FetchTests(Fixture):
    def pin_file(self, digest=DIGEST):
        return write(self.dir / "pins.toml", pins({LINUX: (LINUX_KEY, digest)}))

    def fetch(self, dest, target=LINUX, pin=None, env_file=None):
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = skia_pin.fetch(target, dest, pin or self.pin_file(), env_file)
        return code, out.getvalue()

    def empty_dest(self):
        dest = self.dir / "skia"
        dest.mkdir()
        return dest

    def test_fetch_fails_before_cargo_on_missing_or_wrong_digest_and_exports_file_url_only_on_match(self):
        dest = self.empty_dest()
        env_file = self.dir / "env"
        code, _ = self.fetch(dest, env_file=env_file)
        self.assertEqual(code, 0)
        self.assertEqual(env_file.read_text(), f"SKIA_BINARIES_URL=file://{dest}/skia-binaries-{{key}}.tar.gz\n")
        self.assertTrue((dest / f"skia-binaries-{LINUX_KEY}.tar.gz").is_file())
        self.assertIn("--proto =https", self.calls.read_text())

    def test_fetch_prints_an_export_line_without_a_github_env_file(self):
        _, printed = self.fetch(self.empty_dest())
        self.assertTrue(printed.startswith("export SKIA_BINARIES_URL=file://"), printed)

    def test_fetch_refuses_non_empty_dest(self):
        self.assertEqual(self.fetch(Path("relative"))[0], 1)
        dest = self.dir / "skia"
        write(dest / "stale", "x")
        self.assertEqual(self.fetch(dest)[0], 1)
        self.assertEqual(self.downloads(), 0)

    def test_fetch_validates_inputs_and_curl_argv(self):
        dest = self.empty_dest()
        self.assertEqual(self.fetch(dest, target="not a triple")[0], 1)
        self.assertEqual(self.downloads(), 0)
        self.assertEqual(self.fetch(dest)[0], 0)
        argv = self.calls.read_text().split()
        for expected in ("--proto", "=https", "--tlsv1.2", "-fsSL", "--retry", "3"):
            self.assertIn(expected, argv)

    def test_fetch_refuses_a_missing_entry_or_a_malformed_digest_before_downloading(self):
        dest = self.empty_dest()
        self.assertEqual(self.fetch(dest, target=WINDOWS)[0], 1)
        self.assertEqual(self.fetch(dest, pin=self.pin_file("ABC"))[0], 1)
        self.assertEqual(self.downloads(), 0)

    def test_fetch_deletes_a_file_whose_digest_differs_and_exports_nothing(self):
        dest = self.empty_dest()
        env_file = self.dir / "env"
        code, _ = self.fetch(dest, pin=self.pin_file("0" * 64), env_file=env_file)
        self.assertEqual(code, 1)
        self.assertEqual(list(dest.iterdir()), [])
        self.assertFalse(env_file.exists())

    def test_fetch_fails_when_curl_fails(self):
        dest = self.empty_dest()
        os.environ["FAKE_CURL_FAIL"] = "1"
        self.assertEqual(self.fetch(dest)[0], 1)


class RecordTests(Fixture):
    def record(self, repo):
        return skia_pin.record(LINUX, repo, repo / "scripts/ci/skia-binaries.toml",
                               tree=fake_tree(LINUX_TREE), today="2026-11-26")

    def test_record_writes_the_owner_as_both_logins(self):
        repo = tree(self.dir / "repo", None)
        self.assertEqual(self.record(repo), 0)
        text = (repo / "scripts/ci/skia-binaries.toml").read_text()
        for expected in (f'key = "{LINUX_KEY}"', f'sha256 = "{DIGEST}"', f'recorded_by = "{OWNER}"',
                         f'confirmed_by = "{OWNER}"', 'recorded = "2026-11-26"', 'tag = "0.153.3"'):
            self.assertIn(expected, text)

    def test_record_replaces_the_entry_of_a_target_and_keeps_the_others(self):
        repo = tree(self.dir / "repo", pins({WINDOWS: (WINDOWS_KEY, "1" * 64), LINUX: (LINUX_KEY, "2" * 64)}))
        self.record(repo)
        text = (repo / "scripts/ci/skia-binaries.toml").read_text()
        self.assertEqual(text.count("[[archive]]"), 2)
        self.assertIn("1" * 64, text)
        self.assertNotIn("2" * 64, text)

    def test_record_fails_when_the_download_fails(self):
        repo = tree(self.dir / "repo", None)
        os.environ["FAKE_CURL_FAIL"] = "1"
        self.assertEqual(self.record(repo), 1)
        self.assertFalse((repo / "scripts/ci/skia-binaries.toml").exists())


class ConfirmTests(Fixture):
    def confirm(self, digest):
        repo = tree(self.dir / "repo", pins({LINUX: (LINUX_KEY, digest)}))
        pin_path = repo / "scripts/ci/skia-binaries.toml"
        before = pin_path.read_text()
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            code = skia_pin.confirm(LINUX, pin_path)
        self.assertEqual(pin_path.read_text(), before)
        return code, out.getvalue()

    def test_confirm_never_writes_and_reports_a_mismatch(self):
        code, out = self.confirm("0" * 64)
        self.assertEqual(code, 1)
        self.assertIn("mismatch", out)

    def test_confirm_prints_target_key_digest_and_a_match(self):
        code, out = self.confirm(DIGEST)
        self.assertEqual(code, 0)
        for part in (LINUX, LINUX_KEY, DIGEST, "match"):
            self.assertIn(part, out)


class AttestTests(Fixture):
    def setUp(self):
        super().setUp()
        self.summary = self.dir / "summary.md"
        os.environ["GITHUB_STEP_SUMMARY"] = str(self.summary)
        os.environ["PR_AUTHOR"] = OWNER
        self.base = tree(self.dir / "base", pins({}))

    def attest(self, head_pins=None, head_owner=OWNER, base=None, bootstrap=False):
        head = tree(self.dir / "head", pins({LINUX: (LINUX_KEY, DIGEST)}) if head_pins is None else head_pins,
                    owner=head_owner)
        out = io.StringIO()
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = skia_pin.attest(base or self.base, head, bootstrap=bootstrap, tree=fake_tree(LINUX_TREE))
        return code, out.getvalue()

    def test_a_change_free_pr_passes_without_network(self):
        code, _ = self.attest(head_pins=pins({}))
        self.assertEqual(code, 0)
        self.assertEqual(self.downloads(), 0)

    def test_the_workflow_runs_attest_in_isolated_mode_and_the_script_still_finds_maintainers_beside_it(self):
        head = tree(self.dir / "head", pins({}))
        script = Path(skia_pin.__file__)
        done = subprocess.run([sys.executable, "-I", str(script), "attest", "--base", str(self.base), "--head", str(head)],
                              capture_output=True, text=True, env=dict(os.environ), check=False)
        self.assertEqual((done.returncode, done.stderr), (0, ""))
        self.assertIn("no pin or maintainers change", done.stdout)

    def test_attest_reads_logins_from_base(self):
        base = tree(self.dir / "base2", pins({}), owner=OTHER)
        os.environ["PR_AUTHOR"] = OTHER
        code, out = self.attest(base=base, head_pins=pins({LINUX: (LINUX_KEY, DIGEST)}, OTHER, OTHER),
                                head_owner=OWNER)
        self.assertEqual(code, 0, out)
        code, _ = self.attest(base=base)
        self.assertEqual(code, 1)

    def test_attest_rejects_foreign_logins(self):
        for author, recorded_by, confirmed_by in ((OTHER, OWNER, OWNER), (OWNER, OTHER, OWNER), (OWNER, OWNER, OTHER)):
            with self.subTest(author=author, recorded_by=recorded_by, confirmed_by=confirmed_by):
                os.environ["PR_AUTHOR"] = author
                code, out = self.attest(head_pins=pins({LINUX: (LINUX_KEY, DIGEST)}, recorded_by, confirmed_by))
                self.assertEqual(code, 1, out)

    def test_attest_accepts_a_recorder_listed_in_base_maintainers_and_rejects_a_broken_head_file(self):
        base = tree(self.dir / "base4", pins({}))
        write(base / ".github/maintainers.toml", f'owner = "{OWNER}"\nmaintainers = ["{OWNER}", "{OTHER}"]\n')
        code, out = self.attest(base=base, head_pins=pins({LINUX: (LINUX_KEY, DIGEST)}, OTHER, OWNER))
        self.assertEqual(code, 0, out)
        head = tree(self.dir / "head5", pins({}))
        write(head / ".github/maintainers.toml", "owner = 7\n")
        with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
            self.assertEqual(skia_pin.attest(self.base, head, tree=fake_tree(LINUX_TREE)), 1)

    def test_attest_rejects_a_key_that_is_not_the_derived_key(self):
        code, out = self.attest(head_pins=pins({LINUX: ("wrong-key", DIGEST)}))
        self.assertEqual(code, 1)
        self.assertIn("key", out)

    def test_attest_second_download_must_match(self):
        code, out = self.attest(head_pins=pins({LINUX: (LINUX_KEY, "0" * 64)}))
        self.assertEqual(code, 1)
        self.assertIn("sha256", out)

    def test_bootstrap_reads_base_maintainers(self):
        code, out = self.attest(bootstrap=True, head_owner=OTHER)
        self.assertEqual(code, 0, out)
        self.assertIn("bootstrap: this PR supplies the checker", out)
        code, _ = self.attest(bootstrap=True, head_pins=pins({LINUX: (LINUX_KEY, DIGEST)}, OTHER, OTHER))
        self.assertEqual(code, 1)

    def test_bootstrap_without_a_base_pin_file_reads_every_archive_as_added(self):
        code, _ = self.attest(base=tree(self.dir / "nobase", None), bootstrap=True)
        self.assertEqual(code, 0)
        self.assertIn(LINUX_KEY, self.summary.read_text())

    def test_attest_flags_maintainers_change(self):
        code, _ = self.attest(head_pins=pins({}), head_owner=OTHER)
        self.assertEqual(code, 0)
        text = self.summary.read_text()
        self.assertIn("maintainers.toml", text)
        self.assertIn("owner", text)

    def test_attest_has_no_api_and_no_token(self):
        source = Path(skia_pin.__file__).read_text()
        for needle in ("api.github.com", "GITHUB_TOKEN", "Authorization", "pull_request_review", "head-sha"):
            self.assertNotIn(needle, source)
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            skia_pin.main(["attest", "--base", "b", "--head", "h", "--pr", "7"])

    def test_attest_summary_lists_strings_to_confirm(self):
        self.attest()
        text = self.summary.read_text()
        self.assertIn("Owner confirmation: NOT checked by CI (ADR-0005 § 13)", text)
        self.assertIn(f"{LINUX} {LINUX_KEY} {DIGEST}", text)

    def test_attest_lists_a_removed_archive(self):
        base = tree(self.dir / "base3", pins({LINUX: (LINUX_KEY, DIGEST)}))
        self.attest(base=base, head_pins=pins({}))
        self.assertIn(f"removed {LINUX} {LINUX_KEY}", self.summary.read_text())

    def test_the_key_is_derived_in_a_clean_environment(self):
        captured = {}

        def run(command, **kwargs):
            captured.update(command=command, **kwargs)
            return subprocess.CompletedProcess(command, 0, LINUX_TREE, "")

        os.environ.update({"RUSTC_WRAPPER": "evil", "CARGO_BUILD_RUSTC_WRAPPER": "evil", "SECRET": "s"})
        head = tree(self.dir / "head", None)
        with mock.patch.object(subprocess, "run", run):
            skia_pin.cargo_tree(LINUX, head)
        self.assertEqual(captured["env"]["RUSTC_WRAPPER"], "")
        self.assertEqual(captured["env"]["CARGO_BUILD_RUSTC_WRAPPER"], "")
        self.assertNotIn("SECRET", captured["env"])
        self.assertIn("--manifest-path", captured["command"])
        self.assertNotEqual(Path(captured["cwd"]), head)

    def test_a_relative_root_names_the_manifest_by_an_absolute_path_as_cargo_runs_in_another_directory(self):
        captured = {}

        def run(command, **kwargs):
            captured.update(command=command, **kwargs)
            return subprocess.CompletedProcess(command, 0, LINUX_TREE, "")

        head = tree(self.dir / "head", None)
        self.addCleanup(os.chdir, os.getcwd())
        os.chdir(self.dir)
        with mock.patch.object(subprocess, "run", run):
            skia_pin.cargo_tree(LINUX, Path("head"))
        manifest = Path(captured["command"][captured["command"].index("--manifest-path") + 1])
        self.assertEqual(manifest, head.resolve() / "Cargo.toml")


if __name__ == "__main__":
    unittest.main()
