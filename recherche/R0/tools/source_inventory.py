#!/usr/bin/env python3
"""Read-only local source audit, pinned to known Wine and ReactOS revisions.
No source modification and no clone/download. Input paths point to existing Git clones.
"""
import argparse
import csv
import json
import re
import subprocess
from pathlib import Path

EXPECTED = {
    'wine': '7736055841885e460a84012193d799a8fd3be713',
    'reactos': '539b424a612dca6260fc2b027455063895040c5d',
}
TARGETS = [
    ('wine', 'loader', 'dlls/ntdll/loader.c'),
    ('wine', 'unix_ntdll', 'dlls/ntdll/unix/file.c'),
    ('wine', 'nt_sync', 'dlls/ntdll/unix/sync.c'),
    ('wine', 'kernelbase_files', 'dlls/kernelbase/file.c'),
    ('wine', 'server_handles', 'server/handle.c'),
    ('wine', 'server_processes', 'server/process.c'),
    ('wine', 'test_nt_file', 'dlls/ntdll/tests/file.c'),
    ('wine', 'test_nt_sync', 'dlls/ntdll/tests/sync.c'),
    ('wine', 'test_nt_objects', 'dlls/ntdll/tests/om.c'),
    ('reactos', 'object_handles', 'ntoskrnl/ob/obhandle.c'),
    ('reactos', 'io_file', 'ntoskrnl/io/iomgr/file.c'),
    ('reactos', 'test_nt_file', 'modules/rostests/winetests/ntdll/file.c'),
    ('reactos', 'wine_sync_map', 'media/doc/WINESYNC.txt'),
]


def git_sha(path):
    return subprocess.check_output(['git', '-C', str(path), 'rev-parse', 'HEAD'], text=True).strip()


def audit(repo_paths):
    revs = {}
    for repo, path in repo_paths.items():
        if not path.is_dir():
            raise ValueError(f'{repo}: clone does not exist: {path}')
        revs[repo] = git_sha(path)
    rows = []
    for repo, subsystem, rel in TARGETS:
        path = repo_paths[repo] / rel
        exists = path.is_file()
        content = path.read_text(encoding='utf-8', errors='replace') if exists else ''
        rows.append({'repository': repo, 'module': subsystem, 'path': rel,
                     'exists': exists, 'lines': len(content.splitlines()) if exists else 0,
                     # TODO / FIXME are manual-review hints, NOT a measure of API gaps.
                     'todo_markers': len(re.findall(r'\bTODO\b', content)),
                     'fixme_markers': len(re.findall(r'\bFIXME\b', content)),
                     'revision': revs[repo]})
    return revs, rows


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--wine', type=Path, required=True)
    ap.add_argument('--reactos', type=Path, required=True)
    ap.add_argument('--out', type=Path, required=True)
    args = ap.parse_args()
    try:
        revs, rows = audit({'wine': args.wine, 'reactos': args.reactos})
    except (OSError, ValueError, subprocess.CalledProcessError) as exc:
        ap.error(str(exc))
    args.out.parent.mkdir(parents=True, exist_ok=True)
    with args.out.open('w', newline='', encoding='utf-8') as file:
        writer = csv.DictWriter(file, fieldnames=list(rows[0]))
        writer.writeheader()
        writer.writerows(rows)
    print(json.dumps({'checked_paths': len(rows), 'present_paths': sum(r['exists'] for r in rows),
                      'revisions': revs, 'matching_expected_revisions':
                      {k: revs[k] == EXPECTED[k] for k in revs}, 'output': str(args.out)}, indent=2))
    if any(revs[k] != EXPECTED[k] for k in revs):
        print('WARNING: at least one checkout differs from the fixed reference revision.')
    if any(not r['exists'] for r in rows):
        print('WARNING: some targeted source paths were not found.')


if __name__ == '__main__':
    main()
