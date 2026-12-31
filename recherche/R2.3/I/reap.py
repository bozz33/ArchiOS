"""Reap this case's known lab fixture only after successful verified delivery."""
from pathlib import Path
import re
import sys
from zipfile import ZipFile

case = Path(sys.argv[1])
with ZipFile("archive/test.zip") as archive:
    expected = archive.read("alpha.txt")
for action in ("cancel", "copy"):
    path = case/action
    if not path.exists():
        continue
    log = (path/"wine.log").read_text(errors="replace")
    paths = set(re.findall(r"WCE staged URI generation=\d+ dir=(/tmp/wce-zip-[a-zA-Z0-9]{6})\n",log))
    if len(paths) != 1:
        raise ValueError("ambiguous staging directory")
    directory = Path(paths.pop())
    if action == "cancel":
        if directory.exists():
            raise ValueError("cancelled directory still present")
    else:
        file = directory/"alpha.txt"
        if (directory.is_symlink() or file.is_symlink() or file.read_bytes() != expected or
            (path/"alpha.txt").read_bytes() != expected or 'XdndFinished from' not in log):
            raise ValueError("unverified copy")
        file.unlink()
        directory.rmdir()
    (path/"clean").write_text("absent\n")
