import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from supervise import clean

EXPECTED=b"archive only R2.3-C2\n"


class Recovery(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory()
        self.addCleanup(tmp.cleanup)
        self.root=Path(tmp.name)/"session"
        self.root.mkdir(mode=0o700)
        self.identity=self.root.lstat()
        self.sub=self.root/"wce-zip-Aa1234"
        self.sub.mkdir(mode=0o700)
        self.file=self.sub/"alpha.txt"

    def reap(self):
        clean(self.root,self.identity,EXPECTED)

    def test_crash_after_publish(self):
        p=subprocess.run([sys.executable,"-c",
            "import os,sys,pathlib; pathlib.Path(sys.argv[1]).write_bytes(sys.argv[2].encode());os._exit(17)",
            str(self.file), EXPECTED.decode()])
        self.assertEqual(p.returncode,17)
        self.reap()
        self.assertFalse(self.root.exists())

    def test_separate_roots(self):
        other=self.root.parent/"other"
        other.mkdir(mode=0o700)
        (other/"wce-zip-Aa1234").mkdir(mode=0o700)
        self.reap()
        self.assertTrue((other/"wce-zip-Aa1234").exists())

    def test_link(self):
        other=self.root.parent/"saved"
        other.write_bytes(EXPECTED)
        self.file.symlink_to(other)
        with self.assertRaises(OSError):
            self.reap()
        self.assertEqual(other.read_bytes(),EXPECTED)

    def test_changed_root(self):
        self.root.rename(self.root.parent/"old")
        self.root.mkdir(mode=0o700)
        with self.assertRaises(ValueError):
            self.reap()

    def test_unknown(self):
        self.file.write_bytes(b"not the fixture")
        with self.assertRaises(ValueError):
            self.reap()
        self.assertTrue(self.file.exists())

    def test_hardlink(self):
        self.file.write_bytes(EXPECTED)
        os.link(self.file,self.root.parent/"other")
        with self.assertRaises(ValueError):
            self.reap()
        self.assertTrue(self.file.exists())
