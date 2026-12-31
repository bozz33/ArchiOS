import hashlib
import os
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch

import snapshot
from check_transfer import check_transfer


class SnapshotTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.dest = Path(temporary.name) / "dest"
        self.dest.mkdir()
        self.file = self.dest / "beta"
        self.file.write_bytes(b"beta")
        self.expected = hashlib.sha256(b"beta").hexdigest()

    def test_swap_before_open_with_same_bytes(self):
        real_open = os.open
        replacement = self.dest.parent / "other"
        replacement.write_bytes(b"beta")

        def swap(path, flags, **kwargs):
            if Path(path).name == "beta":
                os.replace(replacement, self.file)
            return real_open(path, flags, **kwargs)

        with patch.object(snapshot.os, "open", swap), self.assertRaises(ValueError):
            check_transfer(self.dest, "beta", self.expected)

    def test_extra_entry_during_read(self):
        digest = snapshot._digest

        def add_file(fd):
            (self.dest / "extra").touch()
            return digest(fd)

        with patch.object(snapshot, "_digest", add_file), self.assertRaises(ValueError):
            check_transfer(self.dest, "beta", self.expected)

    @unittest.skipUnless(os.name == "posix", "POSIX rename semantics")
    def test_replace_parent_during_read(self):
        digest = snapshot._digest

        def move(fd):
            self.dest.rename(self.dest.parent / "old")
            self.dest.mkdir()
            self.file.write_bytes(b"beta")
            return digest(fd)

        with patch.object(snapshot, "_digest", move), self.assertRaises(ValueError):
            check_transfer(self.dest, "beta", self.expected)

    @unittest.skipUnless(os.name == "posix", "POSIX symlink")
    def test_link(self):
        other = self.dest.parent / "real"
        self.file.rename(other)
        self.file.symlink_to(other)
        with self.assertRaises(ValueError):
            check_transfer(self.dest, "beta", self.expected)
