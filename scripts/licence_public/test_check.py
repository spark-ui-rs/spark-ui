# SPDX-License-Identifier: MIT OR Apache-2.0
"""The reduced public licence check: four rules over the records the public tree carries."""
from __future__ import annotations

import unittest

import check
from public_fixture import FILES, MARKER, Font, build_public
from testrepo import Exec, Gitlink, RepoTestCase

TTF = b"\x00\x01\x00\x00" + b"font bytes"


def findings(output: str, rule: str) -> list[str]:
    return [line for line in output.splitlines() if line.startswith("::error ") and "::%s: " % rule in line]


class CleanTest(RepoTestCase):
    def test_a_tree_that_matches_its_records_is_clean(self):
        public = build_public(self)
        self.assertEqual(public.check("--rev", public.root), (0, ""))

    def test_a_range_checks_base_to_head_and_a_revision_checks_itself(self):
        public = build_public(self)
        added = public.commit("add", {"src/new.rs": b"fn a() {}\n"}, parents=[public.root])
        self.assertEqual(public.check("--base", public.root, "--head", added), (0, ""))
        self.assertEqual(public.check("--rev", added, "--all-history"), (0, ""))


class MarkerTest(RepoTestCase):
    def test_a_new_file_with_the_marker_fails_and_a_later_removal_does_not_clear_it_in_the_range(self):
        public = build_public(self)
        added = public.commit("add", {"src/new.rs": MARKER + b"fn a() {}\n"}, parents=[public.root])
        code, out = public.check("--rev", added)
        self.assertEqual(code, 1, out)
        self.assertIn("file=src/new.rs::", findings(out, "ms-pl-marker")[0])
        removed = public.commit("remove", remove=["src/new.rs"], parents=[added])
        self.assertEqual(public.check("--rev", removed)[0], 0, "no base: only the head commit's own changes count")
        self.assertEqual(public.check("--rev", removed, "--all-history")[0], 1)
        code, out = public.check("--base", public.root, "--head", removed)
        self.assertEqual(code, 1, "the blob was added inside the range\n" + out)

    def test_a_recorded_mention_path_and_a_recorded_notice_blob_are_exempt(self):
        public = build_public(self, mentions=["scripts/data.py"])
        mention = public.commit("mention", {"scripts/data.py": MARKER}, parents=[public.root])
        self.assertEqual(public.check("--rev", mention)[0], 0)
        other = public.commit("other path", {"scripts/other.py": MARKER}, parents=[public.root])
        self.assertEqual(public.check("--rev", other)[0], 1)
        carried = build_public(self, files=dict(FILES, **{"NOTICE.md": MARKER + b"carried\n"}))
        self.assertEqual(carried.check("--rev", carried.root), (0, ""))
        copy = carried.commit("copy", {"docs/copy.md": MARKER + b"carried\n"}, parents=[carried.root])
        self.assertEqual(carried.check("--rev", copy)[0], 0, "the same bytes are the same carried notice")
        edited = carried.commit("edit", {"NOTICE.md": MARKER + b"carried and more\n"}, parents=[carried.root])
        self.assertEqual(carried.check("--rev", edited)[0], 1, "an edited notice is no longer the recorded one")

    def test_a_binary_blob_is_not_scanned(self):
        public = build_public(self)
        head = public.commit("bin", {"data.bin": b"\0" + MARKER}, parents=[public.root])
        self.assertEqual(public.check("--rev", head)[0], 0)


class SubmoduleTest(RepoTestCase):
    def test_a_link_or_a_gitmodules_file_at_any_path_fails_naming_the_path(self):
        public = build_public(self)
        for path, spec in (("deep/up", Gitlink("3" * 40)), (".gitmodules", b"[submodule]\n"),
                           ("a/.GitModules", Exec("#!/bin/sh\n"))):
            with self.subTest(path=path):
                head = public.commit("add " + path, {path: spec}, parents=[public.root])
                code, out = public.check("--rev", head)
                self.assertEqual(code, 1, out)
                self.assertIn("file=%s::" % path, findings(out, "submodule-link")[0])
        harmless = public.commit("docs", {"docs/gitmodules.md": b"x\n"}, parents=[public.root])
        self.assertEqual(public.check("--rev", harmless)[0], 0)


class FontTest(RepoTestCase):
    def test_a_recorded_font_with_its_notice_is_clean(self):
        public = build_public(self, fonts=[Font("assets/a.ttf", TTF)])
        self.assertEqual(public.check("--rev", public.root), (0, ""))

    def test_an_unrecorded_changed_or_unaccepted_font_fails(self):
        public = build_public(self, fonts=[Font("assets/a.ttf", TTF)])
        cases = {"unrecorded": {"assets/b.otf": b"OTTO more"},
                 "sniffed by magic, not by name": {"assets/c.dat": b"wOF2 more"},
                 "changed bytes": {"assets/a.ttf": TTF + b"x"}}
        for name, files in cases.items():
            with self.subTest(case=name):
                head = public.commit(name, files, parents=[public.root])
                code, out = public.check("--rev", head)
                self.assertEqual(code, 1, out)
                self.assertEqual(len(findings(out, "font-licence")), 1, out)
        refused = build_public(self, fonts=[Font("assets/a.ttf", TTF, licence="GPL-3.0")])
        code, out = refused.check("--rev", refused.root)
        self.assertEqual(code, 1, out)
        self.assertIn("GPL-3.0", findings(out, "font-licence")[0])

    def test_a_font_whose_notice_is_gone_or_misses_its_attribution_fails(self):
        font = Font("assets/a.ttf", TTF, licence="CC-BY-4.0", attribution="Font by Someone")
        files = dict(FILES, **{"NOTICE.md": b"Third-party notices\nFont by Someone\n"})
        public = build_public(self, files=files, fonts=[font])
        self.assertEqual(public.check("--rev", public.root), (0, ""))
        stripped = public.commit("strip", {"NOTICE.md": b"Third-party notices\n"}, parents=[public.root])
        self.assertEqual(len(findings(public.check("--rev", stripped)[1], "font-licence")), 1)
        gone = public.commit("gone", remove=["NOTICE.md"], parents=[public.root])
        self.assertEqual(len(findings(public.check("--rev", gone)[1], "font-licence")), 1)


class NoticeTest(RepoTestCase):
    def test_a_missing_or_changed_carried_notice_fails_naming_it(self):
        public = build_public(self)
        gone = public.commit("delete", remove=["NOTICE.md"], parents=[public.root])
        code, out = public.check("--rev", gone)
        self.assertEqual(code, 1, out)
        self.assertIn("file=NOTICE.md::", findings(out, "notice-present")[0])
        edited = public.commit("edit", {"LICENSE": b"changed\n"}, parents=[public.root])
        self.assertIn("file=LICENSE::", findings(public.check("--rev", edited)[1], "notice-present")[0])
        link = public.commit("link", {"LICENSE": Exec("#!/bin/sh\n")}, parents=[public.root])
        self.assertEqual(public.check("--rev", link)[0], 1, "a recorded notice must be a regular file with its bytes")


class RecordsTest(RepoTestCase):
    def test_a_missing_or_malformed_record_exits_2_and_findings_never_do(self):
        bad = {"not json": b"{", "not an object": b"[]", "a key missing": b"{}",
               "duplicate key": b'{"font_licences": [], "font_licences": []}',
               "unknown licence id type": b'{"font_licences": [1], "fonts": [], "notices": [], "ms_pl_mentions": []}'}
        for name, data in bad.items():
            with self.subTest(records=name):
                public = build_public(self, records=data)
                code, out = public.check("--rev", public.root)
                self.assertEqual(code, 2, out)
                self.assertTrue(out.startswith("::error::records: "), out)
        missing = build_public(self)
        head = missing.commit("drop", remove=[check.RECORDS], parents=[missing.root])
        self.assertEqual(missing.check("--rev", head)[0], 2)

    def test_a_bad_digest_or_duplicate_row_is_malformed(self):
        public = build_public(self, fonts=[Font("assets/a.ttf", TTF)])
        edits = {"short digest": lambda d: d["notices"][0].update(sha256="ab"),
                 "duplicate notice": lambda d: d["notices"].append(dict(d["notices"][0])),
                 "relative path": lambda d: d["notices"][0].update(path="../x"),
                 "extra field": lambda d: d["fonts"][0].update(extra="x")}
        for name, edit in edits.items():
            with self.subTest(edit=name):
                head = public.with_records(edit)
                self.assertEqual(public.check("--rev", head)[0], 2)

    def test_usage_errors_exit_2(self):
        public = build_public(self)
        for argv in (["--bogus"], ["--rev", public.root, "--base", public.root], ["--base", public.root],
                     ["--rev", "nonexistent-ref"], ["--all-history", "--base", public.root, "--head", public.root]):
            with self.subTest(argv=argv):
                self.assertEqual(public.check(*argv)[0], 2)

    def test_output_is_escaped_workflow_commands(self):
        public = build_public(self)
        head = public.commit("hostile", {"a\n::error::x,y": MARKER}, parents=[public.root])
        code, out = public.check("--rev", head)
        self.assertEqual(code, 1)
        self.assertEqual(len(out.splitlines()), 1, out)


if __name__ == "__main__":
    unittest.main()
