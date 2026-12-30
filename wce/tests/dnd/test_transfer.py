import hashlib
import tempfile
import unittest
from pathlib import Path

from check_transfer import check_transfer


class TransferTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.dest = Path(temp.name)
        self.alpha = self.dest / "alpha.txt"
        self.beta = self.dest / "beta.txt"
        self.expected = ("beta.txt", hashlib.sha256(b"B").hexdigest())

    def test_cancel_then_new_copy(self):
        check_transfer(self.dest)
        self.beta.write_bytes(b"B")
        check_transfer(self.dest, *self.expected)

    def test_cancel_must_be_empty(self):
        self.alpha.write_bytes(b"A")
        with self.assertRaises(ValueError):
            check_transfer(self.dest)

    def test_refusal_is_not_success(self):
        with self.assertRaises(ValueError):
            check_transfer(self.dest, *self.expected)

    def test_previous_name(self):
        self.alpha.write_bytes(b"B")
        with self.assertRaises(ValueError):
            check_transfer(self.dest, *self.expected)

    def test_previous_content(self):
        self.beta.write_bytes(b"A")
        with self.assertRaises(ValueError):
            check_transfer(self.dest, *self.expected)

    def test_extra_file(self):
        self.beta.write_bytes(b"B")
        self.alpha.write_bytes(b"A")
        with self.assertRaises(ValueError):
            check_transfer(self.dest, *self.expected)

    def test_directory(self):
        self.beta.mkdir()
        with self.assertRaises(ValueError):
            check_transfer(self.dest, *self.expected)
