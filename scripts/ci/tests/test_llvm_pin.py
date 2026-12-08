"""Tests of llvm_pin.py: the pinned LLVM archive that supplies libclang to the Windows Skia build (ADR-0036; T-000027).

A small `.tar.xz` fixture, a fake `curl` on PATH and no network. Only the DLL load is left to the runner.
"""

from __future__ import annotations

import contextlib
import hashlib
import io
import json
import os
import re
import shlex
import shutil
import subprocess
import tarfile
import tempfile
import types
import unittest
from pathlib import Path
from unittest import mock

import llvm_pin
import testsupport

VERSION = "22.1.8"
TARGET = "x86_64-pc-windows-msvc"
TOP = f"clang+llvm-{VERSION}-{TARGET}"
RELEASE_DIGEST = "d96c2cc1736f4eb7fa43cb9bbdf56d93551a9ae0a9aadb9c99c3c3b2b712a234"
RELEASE_BYTES = 862053924
RELEASE_URL = f"https://github.com/llvm/llvm-project/releases/download/llvmorg-{VERSION}/clang%2Bllvm-{VERSION}-{TARGET}.tar.xz"
MEMBER_MAX = 256 << 20
EXTRACT_MAX = 512 << 20
DLL = b"the dll"
GOOD = {
    "bin/libclang.dll": DLL,
    "lib/clang/22/include/stddef.h": b"stddef",
    "lib/clang/22/include/sub/avx.h": b"avx",
    "bin/clang.exe": b"not extracted",
    "include/clang-c/Index.h": b"not extracted",
    "lib/libclang.dll": b"a second libclang.dll, not extracted",
}


def toml_text(**values) -> str:
    """A pin file; a value of None leaves its key out."""
    defaults = {"version": VERSION, "target": TARGET, "sha256": RELEASE_DIGEST, "archive_bytes": RELEASE_BYTES,
                "member_max_bytes": MEMBER_MAX, "extract_max_bytes": EXTRACT_MAX, "recorded": "2026-12-07",
                "recorded_by": "octo-owner", "confirmed_by": "octo-owner"}
    merged = {**defaults, **values}
    return "".join(f"{key} = {json.dumps(value)}\n" for key, value in merged.items() if value is not None)


def add_member(tar: tarfile.TarFile, name: str, data: bytes = b"", kind: bytes = tarfile.REGTYPE, link: str = "") -> None:
    info = tarfile.TarInfo(name)
    info.type = kind
    info.mode = 0o644
    info.linkname = link
    info.size = len(data) if kind == tarfile.REGTYPE else 0
    tar.addfile(info, io.BytesIO(data) if kind == tarfile.REGTYPE else None)


def build_archive(path: Path, members: dict[str, bytes] | None = None, extra=()) -> None:
    """A `.tar.xz` of members (names under the top directory) and extra (name, data, kind, link) as given."""
    with tarfile.open(path, "w:xz") as tar:
        for name, data in (GOOD if members is None else members).items():
            add_member(tar, f"{TOP}/{name}", data)
        for member in extra:
            add_member(tar, *member)


class Fixture(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.dir = Path(self.tmp.name)
        self.archive = self.dir / "llvm.tar.xz"
        build_archive(self.archive)
        self.curl = testsupport.FakeCurl(self.dir, self.archive)
        patcher = mock.patch.dict(os.environ, {**self.curl.environ(), "HOME": self.tmp.name}, clear=True)
        patcher.start()
        self.addCleanup(patcher.stop)
        self.dest = self.dir / "llvm"
        self.dest.mkdir()
        self.env_file = self.dir / "env"

    def pin_file(self, **values) -> Path:
        """A pin of the fixture archive as it is now; `values` override keys."""
        body = self.archive.read_bytes()
        pinned = {"sha256": hashlib.sha256(body).hexdigest(), "archive_bytes": len(body)}
        path = self.dir / "pin.toml"
        path.write_text(toml_text(**{**pinned, **values}), encoding="utf-8")
        return path

    def fetch(self, pin: Path | None = None, dest=None, env_file="default") -> tuple[int, str]:
        out = io.StringIO()
        env = self.env_file if env_file == "default" else env_file
        with contextlib.redirect_stdout(out), contextlib.redirect_stderr(out):
            code = llvm_pin.fetch(self.dest if dest is None else dest, pin or self.pin_file(), env)
        return code, out.getvalue()

    def env_lines(self, root: Path | None = None) -> str:
        """What a fetch into `root` hands to the next steps: libclang's directory, then its resource headers first."""
        root = self.dest if root is None else root
        return f"LIBCLANG_PATH={root / 'bin'}\nBINDGEN_EXTRA_CLANG_ARGS=-resource-dir {root.as_posix()}/lib/clang/22\n"

    def extracted(self) -> list[str]:
        return sorted(path.relative_to(self.dest).as_posix() for path in self.dest.rglob("*") if path.is_file())


class PinTests(Fixture):
    def test_pin_refuses_floating_or_malformed_values_before_downloading(self):
        bad = {
            "version": ["latest", "22.1.8-rc1", "22.1.8/../x", "22.1", "22.1.8\n", ""],
            "target": [f"{TARGET}/x", "aarch64-pc-windows-msvc", "../x", f"{TARGET}\n"],
            "sha256": [RELEASE_DIGEST.upper(), RELEASE_DIGEST[:63], "g" * 64, f"{RELEASE_DIGEST}\n"],
        }
        for key, values in bad.items():
            for value in values:
                with self.subTest(key=key, value=value):
                    pin = self.pin_file(**{key: value})
                    with self.assertRaises(llvm_pin.PinError):
                        llvm_pin.read_pin(pin)
                    self.assertEqual(self.fetch(pin)[0], 1)
                    self.assertEqual(self.curl.downloads(), 0)
                    self.assertFalse(self.env_file.exists())

    def test_pin_refuses_missing_or_non_positive_caps(self):
        for key in llvm_pin.SIZE_KEYS:
            for value in (None, 0, -1, "862053924", True, 1.5):
                with self.subTest(key=key, value=value):
                    pin = self.pin_file(**{key: value})
                    with self.assertRaises(llvm_pin.PinError):
                        llvm_pin.read_pin(pin)
                    self.assertEqual(self.fetch(pin)[0], 1)
                    self.assertEqual(self.curl.downloads(), 0)

    def test_the_recorded_pin_names_the_reviewed_release_and_a_constant_url(self):
        pin = llvm_pin.read_pin(llvm_pin.PIN_PATH)
        self.assertEqual((pin.version, pin.target, pin.sha256, pin.archive_bytes), (VERSION, TARGET, RELEASE_DIGEST, RELEASE_BYTES))
        self.assertEqual(llvm_pin.url(pin), RELEASE_URL)


class VersionTests(unittest.TestCase):
    def test_check_version_accepts_only_the_pinned_version(self):
        for reported in (f"clang version {VERSION}", f"clang version {VERSION} (https://github.com/llvm/llvm-project)"):
            with self.subTest(reported=reported):
                self.assertTrue(llvm_pin.check_version(reported, VERSION))
        for reported in ("clang version 22.1.80", "clang version 22.1.8-rc1", "clang version 22.1.7", "clang version 23.1.7",
                         "clang version 22.1.8x", "Apple clang version 22.1.8", f" clang version {VERSION}", ""):
            with self.subTest(reported=reported):
                self.assertFalse(llvm_pin.check_version(reported, VERSION))

    def test_version_loads_only_an_absolute_libclang_path_from_the_environment(self):
        with tempfile.TemporaryDirectory() as root:
            pin = Path(root) / "pin.toml"
            pin.write_text(toml_text(), encoding="utf-8")
            bin_dir = Path(root) / "bin"
            bin_dir.mkdir()
            dll = bin_dir / "libclang.dll"
            dll.write_bytes(DLL)
            include = Path(root) / "lib/clang/22/include"
            include.mkdir(parents=True)
            (include / "stddef.h").write_bytes(b"stddef")
            args = f"-resource-dir {include.parent.as_posix()}"
            loaded: list[Path] = []

            def load(path: Path) -> str:
                loaded.append(path)
                return f"clang version {VERSION} (fixture)"

            for unusable in (None, "", "bin", str(Path(root) / "missing")):
                with self.subTest(libclang_dir=unusable), contextlib.redirect_stderr(io.StringIO()):
                    self.assertEqual(llvm_pin.version(pin, unusable, args, load), 1)
            self.assertEqual(loaded, [])
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertEqual(llvm_pin.version(pin, str(bin_dir), args, load), 0)
            self.assertEqual(loaded, [dll])
            self.assertEqual(out.getvalue(), f"libclang {dll}: clang version {VERSION} (fixture)\nresource headers {include}\n")
            with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(llvm_pin.version(pin, str(bin_dir), args, lambda path: "clang version 22.1.7"), 1)

    def test_version_proves_the_resource_dir_is_the_pinned_tree(self):
        """bindgen asks the clang on PATH for its include dirs, passing it these arguments. Only `-resource-dir`
        makes that clang report the pinned headers instead of the image's LLVM 20 (F-1); an `-isystem` of the pinned
        dir beside the image's resource dir hides the ucrt behind two include_next guards (F-5)."""
        with tempfile.TemporaryDirectory() as root:
            pin = Path(root) / "pin.toml"
            pin.write_text(toml_text(), encoding="utf-8")
            (Path(root) / "bin").mkdir()
            (Path(root) / "bin/libclang.dll").write_bytes(DLL)
            include = Path(root) / "lib/clang/22/include"
            include.mkdir(parents=True)
            image = "C:/Program Files/LLVM/lib/clang/20"
            pinned = f"-resource-dir {include.parent.as_posix()}"

            def check(args, stddef=True):
                (include / "stddef.h").unlink(missing_ok=True)
                if stddef:
                    (include / "stddef.h").write_bytes(b"stddef")
                err = io.StringIO()
                with contextlib.redirect_stdout(io.StringIO()), contextlib.redirect_stderr(err):
                    code = llvm_pin.version(pin, str(Path(root) / "bin"), args, lambda path: f"clang version {VERSION}")
                return code, err.getvalue()

            self.assertEqual(check(pinned)[0], 0)
            self.assertEqual(check(shlex.join(["-resource-dir", include.parent.as_posix(), "-DX=1"]))[0], 0)
            for label, args, stddef in (("unset", None, True), ("empty", "", True),
                                        ("the image's LLVM 20", shlex.join(["-resource-dir", image]), True),
                                        ("pinned dir after the image's", f"{shlex.join(['-resource-dir', image])} {pinned}", True),
                                        ("-isystem of the pinned headers (run 2)", f"-isystem {include.as_posix()}", True),
                                        ("-I instead of -resource-dir", f"-I {include.parent.as_posix()}", True),
                                        ("the include dir, not its parent", f"-resource-dir {include.as_posix()}", True),
                                        ("a sibling of the pinned dir", f"-resource-dir {include.parent.as_posix()}2", True),
                                        ("unbalanced quote", f"-resource-dir '{include.parent.as_posix()}", True),
                                        ("pinned dir without stddef.h", pinned, False)):
                with self.subTest(label):
                    code, err = check(args, stddef)
                    self.assertEqual(code, 1)
                    self.assertIn("BINDGEN_EXTRA_CLANG_ARGS" if stddef else "stddef.h", err)


class FetchTests(Fixture):
    def test_mismatch_deletes_the_archive_and_exports_nothing(self):
        code, output = self.fetch(self.pin_file(sha256="0" * 64))
        self.assertEqual(code, 1)
        self.assertIn("sha256", output)
        self.assertEqual(list(self.dest.iterdir()), [])
        self.assertFalse(self.env_file.exists())
        self.assertEqual(self.curl.downloads(), 1)

    def test_match_exports_libclang_path_and_uses_hardened_curl(self):
        code, _ = self.fetch()
        self.assertEqual(code, 0)
        self.assertEqual(self.env_file.read_text(), self.env_lines())
        argv = self.curl.argv()
        for expected in ("--proto", "=https", "--tlsv1.2", "-fsSL", "--retry", "3", "--max-filesize", str(self.archive.stat().st_size), RELEASE_URL):
            self.assertIn(expected, argv)
        self.assertEqual(self.curl.downloads(), 1)

    def test_download_cap_and_size_mismatch_fail_before_hashing(self):
        with mock.patch.object(llvm_pin.skia_pin, "sha256_of") as digest:
            code, output = self.fetch(self.pin_file(archive_bytes=self.archive.stat().st_size + 1))
            self.assertEqual(code, 1)
            self.assertIn(str(self.archive.stat().st_size), output)
            digest.assert_not_called()
        self.assertEqual(list(self.dest.iterdir()), [])
        os.environ.update({"FAKE_CURL_FAIL": "1", "FAKE_CURL_EXIT": "63"})
        self.assertEqual(self.fetch()[0], 1)
        self.assertFalse(self.env_file.exists())

    def test_extracts_only_libclang_and_its_headers(self):
        self.assertEqual(self.fetch()[0], 0)
        self.assertEqual(self.extracted(), ["bin/libclang.dll", "lib/clang/22/include/stddef.h", "lib/clang/22/include/sub/avx.h"])
        self.assertEqual((self.dest / "bin/libclang.dll").read_bytes(), DLL)

    def test_refuses_an_unsafe_or_foreign_member_and_writes_nothing_outside_dest(self):
        include = f"{TOP}/lib/clang/22/include"
        bad = {
            "parent": (f"{TOP}/../x", b"x", tarfile.REGTYPE, ""),
            "inside the allow-list": (f"{include}/../../../../x", b"x", tarfile.REGTYPE, ""),
            "absolute": ("/x", b"x", tarfile.REGTYPE, ""),
            "drive letter": ("C:\\x", b"x", tarfile.REGTYPE, ""),
            "backslash": (f"{TOP}\\bin\\libclang.dll", b"x", tarfile.REGTYPE, ""),
            "other top directory": ("other/bin/libclang.dll", b"x", tarfile.REGTYPE, ""),
            "symlink": (f"{include}/link.h", b"", tarfile.SYMTYPE, "/etc/passwd"),
            "hardlink": (f"{include}/hard.h", b"", tarfile.LNKTYPE, f"{TOP}/bin/clang.exe"),
            "device": (f"{include}/dev.h", b"", tarfile.CHRTYPE, ""),
            "fifo": (f"{TOP}/bin/libclang.dll", b"", tarfile.FIFOTYPE, ""),
        }
        for label, member in bad.items():
            with self.subTest(label):
                build_archive(self.archive, extra=[member])
                code, _ = self.fetch(self.pin_file())
                self.assertEqual(code, 1)
                self.assertEqual(list(self.dest.iterdir()), [])
                self.assertFalse(self.env_file.exists())
                self.assertFalse((self.dir / "x").exists())

    def test_refuses_a_member_named_twice(self):
        build_archive(self.archive, extra=[(f"{TOP}/bin/libclang.dll", b"again", tarfile.REGTYPE, "")])
        self.assertEqual(self.fetch(self.pin_file())[0], 1)
        self.assertEqual(list(self.dest.iterdir()), [])

    def test_missing_required_member_fails_names_it_and_leaves_dest_empty(self):
        for missing in ("bin/libclang.dll", "lib/clang/22/include/stddef.h"):
            with self.subTest(missing):
                build_archive(self.archive, {name: data for name, data in GOOD.items() if name != missing})
                code, output = self.fetch(self.pin_file())
                self.assertEqual(code, 1)
                self.assertIn(f"missing member {TOP}/{missing}", output)
                self.assertEqual(list(self.dest.iterdir()), [])
                self.assertFalse(self.env_file.exists())

    def test_member_or_total_over_cap_fails_and_deletes_partial_output(self):
        for label, caps, expected in (("member", {"member_max_bytes": len(DLL) - 1}, f"member {TOP}/bin/libclang.dll is {len(DLL)} bytes, cap {len(DLL) - 1}"),
                                      ("total", {"extract_max_bytes": len(DLL) + 1}, "bytes, cap")):
            with self.subTest(label):
                code, output = self.fetch(self.pin_file(**caps))
                self.assertEqual(code, 1)
                self.assertIn(expected, output)
                self.assertEqual(list(self.dest.iterdir()), [])
                self.assertFalse(self.env_file.exists())

    def test_overwrites_and_reports_a_previous_libclang_path(self):
        os.environ["LIBCLANG_PATH"] = "C:\\image\\llvm\\bin"
        code, output = self.fetch()
        self.assertEqual(code, 0)
        self.assertTrue(output.startswith("LIBCLANG_PATH was: C:\\image\\llvm\\bin\n"), output)
        self.assertIn("BINDGEN_EXTRA_CLANG_ARGS was: unset\n", output)
        self.assertEqual(self.env_file.read_text(), self.env_lines())
        del os.environ["LIBCLANG_PATH"]
        other = self.dir / "other"
        other.mkdir()
        code, output = self.fetch(dest=other, env_file=None)
        self.assertEqual(code, 0)
        self.assertTrue(output.startswith("LIBCLANG_PATH was: unset\n"), output)
        self.assertIn(f"export LIBCLANG_PATH={other / 'bin'}", output)
        self.assertIn(f"export BINDGEN_EXTRA_CLANG_ARGS=-resource-dir {other.as_posix()}/lib/clang/22", output)

    def test_overwrites_and_reports_a_previous_bindgen_extra_clang_args(self):
        os.environ["BINDGEN_EXTRA_CLANG_ARGS"] = "-I C:/image/include"
        code, output = self.fetch()
        self.assertEqual(code, 0)
        self.assertIn("BINDGEN_EXTRA_CLANG_ARGS was: -I C:/image/include\n", output)
        self.assertEqual(self.env_file.read_text(), self.env_lines())

    def test_a_dest_with_a_space_or_a_quote_still_reaches_bindgen_as_one_argument(self):
        for name in ("with space", "it's"):
            with self.subTest(name):
                root = self.dir / name
                root.mkdir()
                self.assertEqual(self.fetch(dest=root)[0], 0)
                line = self.env_file.read_text().splitlines()[1]
                key, value = line.split("=", 1)
                self.assertEqual(key, "BINDGEN_EXTRA_CLANG_ARGS")
                self.assertEqual(shlex.split(value), ["-resource-dir", f"{root.as_posix()}/lib/clang/22"])
                self.env_file.unlink()

    def test_refuses_without_the_tarfile_data_filter(self):
        with mock.patch.object(llvm_pin, "tarfile", types.SimpleNamespace()):
            code, output = self.fetch()
        self.assertEqual(code, 1)
        self.assertIn("data filter", output)
        self.assertEqual(self.curl.downloads(), 0)
        self.assertFalse(self.env_file.exists())

    def test_sc5_refuses_an_unsafe_or_non_empty_dest_and_leaves_the_env_file_alone(self):
        stale = self.dir / "stale"
        (stale / "kept").mkdir(parents=True)
        for label, dest in (("relative", Path("relative")), ("newline", self.dir / "a\nb"), ("heredoc", self.dir / "a<<b"),
                            ("non-empty", stale)):
            with self.subTest(label):
                self.assertEqual(self.fetch(dest=dest)[0], 1)
                self.assertEqual(self.curl.downloads(), 0)
                self.assertFalse(self.env_file.exists())
        self.assertTrue((stale / "kept").is_dir())


class MainTests(Fixture):
    def test_main_fetch_and_version_use_the_environment_of_the_runner(self):
        pin = self.pin_file()
        os.environ["GITHUB_ENV"] = str(self.env_file)
        with contextlib.redirect_stdout(io.StringIO()):
            self.assertEqual(llvm_pin.main(["fetch", "--dest", str(self.dest), "--pin", str(pin)]), 0)
        self.assertEqual(self.env_file.read_text(), self.env_lines())
        os.environ["LIBCLANG_PATH"] = str(self.dest / "bin")
        os.environ["BINDGEN_EXTRA_CLANG_ARGS"] = self.env_file.read_text().splitlines()[1].split("=", 1)[1]
        out = io.StringIO()
        with mock.patch.object(llvm_pin, "libclang_version", return_value=f"clang version {VERSION}"), \
                contextlib.redirect_stdout(out):
            self.assertEqual(llvm_pin.main(["version", "--pin", str(pin)]), 0)
        self.assertIn(f"clang version {VERSION}", out.getvalue())

    def test_main_refuses_a_command_it_does_not_know(self):
        with contextlib.redirect_stderr(io.StringIO()), self.assertRaises(SystemExit):
            llvm_pin.main(["download"])


class WorkflowTests(unittest.TestCase):
    text = (Path(__file__).resolve().parents[3] / ".github/workflows/baseline.yml").read_text(encoding="utf-8")

    def skia_windows(self) -> str:
        job = self.text.split("\n  skia-windows:\n", 1)[1]
        return job.split("\n  report-failure:\n", 1)[0]

    def test_skia_windows_pins_libclang_before_the_build(self):
        job = self.skia_windows()
        fetch = 'run: python3 scripts/ci/llvm_pin.py fetch --dest "$RUNNER_TEMP/llvm"'
        guard = "run: python3 scripts/ci/llvm_pin.py version"
        order = [job.index(marker) for marker in
                 ("- name: Fetch the pinned LLVM (libclang)", fetch, "- name: libclang is the pinned LLVM", guard,
                  "- name: Build the Skia crates")]
        self.assertEqual(order, sorted(order))
        for forbidden in ("choco", "winget", "latest", "continue-on-error"):
            self.assertNotIn(forbidden, job)

    def provenance_step(self) -> str:
        """The script of the last step of the Skia job: it reads what the build script printed."""
        step = self.skia_windows().split("      - name: Skia came from the pinned archive\n", 1)[1]
        body = re.search(r"        run: \|\n((?:          .*\n)+)", step)
        return "".join(line[10:] + "\n" for line in body.group(1).splitlines())

    def run_provenance_step(self, runner_temp: str, output: str | None) -> subprocess.CompletedProcess:
        """The step in bash, over one `output` file of a build script, with RUNNER_TEMP as given (F-6)."""
        bash = shutil.which("bash")
        if bash is None:
            self.skipTest("no bash")
        with tempfile.TemporaryDirectory() as work:
            if not Path(runner_temp).is_absolute():
                Path(work, runner_temp).mkdir()
            build = Path(work, "target/debug/build/skia-bindings-0123abcd")
            build.mkdir(parents=True)
            if output is not None:
                (build / "output").write_text(output, encoding="utf-8", newline="")
            env = {"PATH": os.environ["PATH"], "RUNNER_TEMP": runner_temp}
            return subprocess.run([bash, "--noprofile", "--norc", "-e", "-o", "pipefail", "-c", self.provenance_step()],
                                  cwd=work, env=env, capture_output=True, text=True, timeout=60, check=False)

    def test_the_provenance_step_reads_the_url_the_build_script_printed_on_windows_and_linux(self):
        """The runner's temp dir has a backslash on Windows and the build script prints the URL cargo was given, with
        the backslash the pin step wrote (run 48007958350); the same text must pass there and on Linux."""
        archive = "skia-binaries-0123abcd-x86_64-pc-windows-msvc-ganesh-gl.tar.gz"
        installed = "DOWNLOAD AND INSTALL SUCCEEDED\n"

        def printed(url: str, tail: str = installed, eol: str = "\n") -> str:
            return f"TRYING TO DOWNLOAD AND INSTALL SKIA BINARIES: m/k{eol}  FROM: {url}{eol}{tail.replace(chr(10), eol)}"

        with tempfile.TemporaryDirectory() as linux_temp:
            real = Path(linux_temp).resolve().as_posix()
            accepted = (
                ("windows", "D:\\a\\_temp", printed(f"file://D:\\a\\_temp\\skia/{archive}")),
                ("windows, CRLF", "D:\\a\\_temp", printed(f"file://D:\\a\\_temp\\skia/{archive}", eol="\r\n")),
                ("windows, forward slashes", "D:\\a\\_temp", printed(f"file://D:/a/_temp/skia/{archive}")),
                ("linux", real, printed(f"file://{real}/skia/{archive}")),
            )
            for label, temp, output in accepted:
                with self.subTest(label):
                    done = self.run_provenance_step(temp, output)
                    self.assertEqual(done.returncode, 0, done.stderr)
            refused = (
                ("another directory", "D:\\a\\_temp", printed(f"file://D:\\a\\other\\skia/{archive}")),
                ("a sibling of the temp dir", "D:\\a\\_temp", printed(f"file://D:\\a\\_temp2\\skia/{archive}")),
                ("a sibling of skia", "D:\\a\\_temp", printed(f"file://D:\\a\\_temp\\skia2/{archive}")),
                ("downloaded", "D:\\a\\_temp", printed(f"https://github.com/rust-skia/skia-binaries/{archive}")),
                ("install failed", "D:\\a\\_temp", printed(f"file://D:\\a\\_temp\\skia/{archive}",
                                                          "DOWNLOAD AND INSTALL FAILED: x\n")),
                ("no install line", "D:\\a\\_temp", printed(f"file://D:\\a\\_temp\\skia/{archive}", "")),
                ("linux, another directory", real, printed(f"file://{real}2/skia/{archive}")),
                ("no output file", "D:\\a\\_temp", None),
            )
            for label, temp, output in refused:
                with self.subTest(label):
                    self.assertEqual(self.run_provenance_step(temp, output).returncode, 1)

    def test_baseline_keeps_its_read_only_surface(self):
        self.assertNotIn("pull_request", self.text)
        self.assertIn("\npermissions:\n  contents: read\n", self.text)
        self.assertIn("persist-credentials: false", self.skia_windows())


if __name__ == "__main__":
    unittest.main()
