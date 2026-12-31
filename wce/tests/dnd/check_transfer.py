"""Check an isolated drag destination against a pre-recorded source digest."""
import argparse
from snapshot import inspect_directory
import re
from pathlib import Path


def check_transfer(directory, name=None, sha256=None):
    """Require an empty destination on cancel or exactly one specified file."""
    if (name is None) != (sha256 is None):
        raise ValueError("name and digest must be supplied together")
    if sha256 is not None and not re.fullmatch(r"[0-9a-fA-F]{64}", sha256):
        raise ValueError("invalid SHA-256")
    actual = inspect_directory(directory, name)
    if name is not None and actual != sha256.lower():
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
