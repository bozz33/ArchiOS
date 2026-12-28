#!/usr/bin/env python3
"""Compare JSONL behavioural probe results recorded on native Windows and Wine.
Requires Python 3.9+, no dependencies. Each unique `case` is compared exactly.
"""
import argparse
import json
import sys
from pathlib import Path


def read_results(path):
    records = {}
    for line_number, line in enumerate(Path(path).read_text(encoding='utf-8-sig').splitlines(), 1):
        if not line.strip():
            continue
        try:
            item = json.loads(line)
        except json.JSONDecodeError as exc:
            raise ValueError(f'{path}:{line_number}: invalid JSON: {exc}') from exc
        if not isinstance(item, dict) or not isinstance(item.get('case'), str) or not item['case']:
            raise ValueError(f'{path}:{line_number}: record requires nonempty case field')
        if item['case'] in records:
            raise ValueError(f'{path}:{line_number}: duplicate case {item["case"]}')
        records[item['case']] = item
    if not records:
        raise ValueError(f'{path}: empty result file')
    return records


def compare(reference, candidate):
    cases = sorted(set(reference) | set(candidate))
    rows = []
    for case in cases:
        left, right = reference.get(case), candidate.get(case)
        if left is None:
            state = 'EXTRA_IN_WINE'
        elif right is None:
            state = 'MISSING_IN_WINE'
        elif left == right:
            state = 'MATCH'
        else:
            state = 'DIFF'
        rows.append({'case': case, 'state': state,
                     'windows': left, 'wine': right})
    return rows


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--windows', required=True, help='Native Windows JSONL')
    ap.add_argument('--wine', required=True, help='Wine JSONL')
    ap.add_argument('--out', required=True, help='Output JSON report')
    args = ap.parse_args()
    try:
        rows = compare(read_results(args.windows), read_results(args.wine))
    except (OSError, ValueError) as exc:
        ap.error(str(exc))
    counts = {k: sum(r['state'] == k for r in rows) for k in
              ('MATCH','DIFF','MISSING_IN_WINE','EXTRA_IN_WINE')}
    report = {'schema_version': 1, 'reference': str(args.windows),
              'candidate': str(args.wine), 'counts': counts,
              'tests_compared': len(rows), 'cases': rows,
              'caution': 'This reports agreement only for the cases executed, not 100% compatibility.'}
    target = Path(args.out)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(json.dumps(report, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
    for row in rows:
        print(f'{row["state"]:15s} {row["case"]}')
    print('TOTAL:', counts)
    return 0 if counts['DIFF'] == counts['MISSING_IN_WINE'] == counts['EXTRA_IN_WINE'] == 0 else 1


if __name__ == '__main__':
    sys.exit(main())
