"""Unit tests for the agent-sandbox policy engine.

Pure-function tests: no bubblewrap installation required. Integration against
real bubblewrap is a separate CI job (see .github/workflows/ci.yml).
"""
from __future__ import annotations

import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "src"))

from sandbox import (  # noqa: E402
    PLATFORM_ROOT,
    FileSystemPolicy,
    NetworkMode,
    PolicyError,
    build_bwrap_argv,
    escapes_via_symlink,
    expand_unreadable_globs,
    is_within_allowed_write_paths,
)

ROOT = "/"


class PassthroughTests(unittest.TestCase):
    def test_full_write_and_full_network_is_not_wrapped(self):
        policy = FileSystemPolicy(writable_roots=(str(ROOT),))
        result = build_bwrap_argv(["echo", "hi"], policy, Path("/tmp"),
                                  NetworkMode(full_access=True, isolated=False))
        self.assertFalse(result.wrapped)
        self.assertEqual(result.argv, ["echo", "hi"])
        self.assertIn("passthrough", result.notes[0])

    def test_full_write_with_isolated_network_is_wrapped_for_network_only(self):
        policy = FileSystemPolicy(writable_roots=(str(ROOT),))
        result = build_bwrap_argv(["echo", "hi"], policy, Path("/tmp"),
                                  NetworkMode(full_access=False, isolated=True))
        self.assertTrue(result.wrapped)
        self.assertTrue(result.network_isolated)
        self.assertIn("--unshare-net", result.argv)
        self.assertEqual(result.argv[-3:], ["--", "echo", "hi"])
        self.assertEqual(result.notes[0], "network-only isolation (full disk write)")


class FilesystemTests(unittest.TestCase):
    def test_default_policy_wraps_read_only_root(self):
        policy = FileSystemPolicy()
        result = build_bwrap_argv(["ls"], policy, Path("/home/work"))
        self.assertTrue(result.wrapped)
        i = result.argv.index("--ro-bind")
        self.assertEqual(result.argv[i:i + 3], ["--ro-bind", "/", "/"])

    def test_writable_root_is_bound(self):
        policy = FileSystemPolicy(writable_roots=("/home/work",))
        argv = build_bwrap_argv(["ls"], policy, Path("/home/work")).argv
        self.assertIn("--bind", argv)
        self.assertIn("/home/work", argv)

    def test_command_is_last_and_prefixed_by_double_dash(self):
        policy = FileSystemPolicy(writable_roots=("/home/work",))
        argv = build_bwrap_argv(["echo", "a", "b"], policy, Path("/home/work")).argv
        self.assertEqual(argv[-(len(["echo", "a", "b"]) + 1)], "--")
        self.assertEqual(argv[-4:], ["--", "echo", "a", "b"])

    def test_relative_writable_root_is_rejected(self):
        with self.assertRaises(PolicyError):
            FileSystemPolicy(writable_roots=("relative/path",))


class MaskingTests(unittest.TestCase):
    def test_glob_expansion_returns_concrete_paths(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            (base / "secret1.txt").write_text("x", encoding="utf-8")
            (base / "secret2.txt").write_text("y", encoding="utf-8")
            (base / "other.txt").write_text("z", encoding="utf-8")
            found = expand_unreadable_globs(["secret*.txt"], base)
            self.assertEqual([p.name for p in found],
                             ["secret1.txt", "secret2.txt"])

    def test_absolute_glob_is_honoured(self):
        with tempfile.TemporaryDirectory() as tmp:
            (Path(tmp) / "k.txt").write_text("x", encoding="utf-8")
            found = expand_unreadable_globs([os.path.join(tmp, "k.txt")], Path("/"))
            self.assertEqual(len(found), 1)

    def test_unreadable_glob_produces_masks(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            (base / "secret.txt").write_text("x", encoding="utf-8")
            policy = FileSystemPolicy(writable_roots=(tmp,),
                                      unreadable_globs=("secret.txt",))
            result = build_bwrap_argv(["ls"], policy, base)
            self.assertTrue(result.masked_paths)
            argv = result.argv
            self.assertIn("/projects/software/null", argv)
            i = argv.index("/projects/software/null")
            self.assertEqual(argv[i - 1], "--ro-bind")

    def test_masking_a_directory_uses_tmpfs(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "creds"
            d.mkdir()
            policy = FileSystemPolicy(writable_roots=(tmp,),
                                      unreadable_globs=("creds",))
            argv = build_bwrap_argv(["ls"], policy, Path(tmp)).argv
            self.assertIn("--tmpfs", argv)
            self.assertIn(str(d), argv)

    def test_protected_create_target_is_masked(self):
        with tempfile.TemporaryDirectory() as tmp:
            policy = FileSystemPolicy(writable_roots=(tmp,),
                                      protected_create_targets=(".ssh",))
            argv = build_bwrap_argv(["ls"], policy, Path(tmp)).argv
            self.assertIn("--tmpfs", argv)
            self.assertIn(os.path.join(tmp, ".ssh"), argv)


class WritePathTests(unittest.TestCase):
    def test_path_inside_writable_root_is_allowed(self):
        self.assertTrue(is_within_allowed_write_paths(
            Path("/home/work/sub/file.txt"), [Path("/home/work")]))

    def test_path_outside_writable_root_is_denied(self):
        self.assertFalse(is_within_allowed_write_paths(
            Path("/etc/passwd"), [Path("/home/work")]))

    def test_prefix_is_not_a_boundary(self):
        self.assertFalse(is_within_allowed_write_paths(
            Path("/home/work-else/x"), [Path("/home/work")]))


class SymlinkTests(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "symlink creation needs POSIX")
    def test_symlink_escaping_root_is_detected(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            (base / "work").mkdir()
            outside = base / "outside"
            outside.mkdir()
            link = base / "work" / "escape"
            os.symlink(outside, link)
            self.assertTrue(escapes_via_symlink(link))

    def test_plain_directory_is_not_flagged(self):
        with tempfile.TemporaryDirectory() as tmp:
            d = Path(tmp) / "plain"
            d.mkdir()
            self.assertFalse(escapes_via_symlink(d))


if __name__ == "__main__":
    unittest.main(verbosity=2)
