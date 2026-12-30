"""Check an isolated drag destination against a pre-recorded source digest."""
import argparse
import hashlib
import re
from pathlib import Path


def check_transfer(directory, name=None, sha256=None):
    """Require an empty destination on cancel or exactly one specified file."""
    directory = Path(directory)
    if directory.is_symlink() or not directory.is_dir():
        raise ValueError("expected a real destination directory")
    if (name is None) != (sha256 is None):
        raise ValueError("name and digest must be supplied together")
    actual = list(directory.iterdir())
    if name is None:
        if actual:
            raise ValueError("unexpected content after cancellation or refusal")
        return
    if not re.fullmatch(r"[0-9a-fA-F]{64}", sha256):
        raise ValueError("invalid SHA-256")
    if len(actual) != 1 or actual[0].name != name:
        raise ValueError("missing, substituted or extra file")
    file = actual[0]
    if file.is_symlink() or not file.is_file():
        raise ValueError("expected a regular file")
    digest = hashlib.sha256()
    with file.open("rb") as stream:
        for block in iter(lambda: stream.read(1024 * 1024), b""):
            digest.update(block)
    if digest.hexdigest() != sha256.lower():
        raise ValueError("wrong content")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--empty", action="store_true")
    mode.add_argument("--copy", nargs=2, metavar=("NAME", "SHA256"))
    args = parser.parse_args()
    try:
        check_transfer(args.directory, *(args.copy or ()))
    except (OSError, ValueError) as error:
        parser.exit(1, f"FAIL {error}\n")
    print("OK")
