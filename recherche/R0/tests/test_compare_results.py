import tempfile
import unittest
from pathlib import Path
import sys
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / 'tools'))
from compare_results import compare, read_results


class ComparatorTests(unittest.TestCase):
    def test_identical_results(self):
        rows = compare({'one': {'case': 'one', 'ok': True}},
                       {'one': {'case': 'one', 'ok': True}})
        self.assertEqual(rows[0]['state'], 'MATCH')

    def test_disagreement(self):
        rows = compare({'one': {'case': 'one', 'ok': True}},
                       {'one': {'case': 'one', 'ok': False}})
        self.assertEqual(rows[0]['state'], 'DIFF')

    def test_missing(self):
        rows = compare({'one': {'case': 'one', 'ok': True}}, {})
        self.assertEqual(rows[0]['state'], 'MISSING_IN_WINE')

    def test_duplicate_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'data.jsonl'
            path.write_text('{"case":"x"}\n{"case":"x"}\n')
            with self.assertRaisesRegex(ValueError, 'duplicate'):
                read_results(path)

    def test_invalid_json_rejected(self):
        with tempfile.TemporaryDirectory() as tmp:
            path = Path(tmp) / 'data.jsonl'
            path.write_text('NOT-JSON\n')
            with self.assertRaisesRegex(ValueError, 'invalid JSON'):
                read_results(path)


if __name__ == '__main__':
    unittest.main()
