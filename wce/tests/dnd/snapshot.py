"""Read a single file from a stable test directory. Trusted parent required."""
import hashlib
import os
import stat
from contextlib import ExitStack
from pathlib import Path


def _identity(st):
    if not st.st_ino:
        raise ValueError("file system lacks stable identities")
    return st.st_dev, st.st_ino, st.st_size, st.st_mtime_ns, st.st_ctime_ns


def _plain(st, kind):
    if (not kind(st.st_mode) or
            getattr(st, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT):
        raise ValueError("unexpected type, link or reparse point")
    return _identity(st)


def _digest(fd):
    digest = hashlib.sha256()
    for block in iter(lambda: os.read(fd, 1024 * 1024), b""):
        digest.update(block)
    return digest.hexdigest()


def inspect_directory(directory, name):
    directory = Path(directory)
    posix = os.name == "posix"
    with ExitStack() as stack:
        before = _plain(directory.lstat(), stat.S_ISDIR)
        parent = None
        if posix:
            parent = os.open(directory, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
            stack.callback(os.close, parent)
            if _identity(os.fstat(parent)) != before:
                raise ValueError("directory changed on open")
        handle = parent if posix else directory
        expected = [] if name is None else [name]
        if os.listdir(handle) != expected:
            raise ValueError("missing, substituted or extra file")
        result = None
        if name is not None:
            path = name if posix else directory / name

            def file_id():
                return _plain(os.stat(path, dir_fd=parent, follow_symlinks=False), stat.S_ISREG)

            original = file_id()
            flags = os.O_RDONLY | getattr(os, "O_BINARY", 0)
            if posix:
                flags |= os.O_NOFOLLOW | os.O_NONBLOCK
            fd = os.open(path, flags, dir_fd=parent)
            stack.callback(os.close, fd)
            opened = _plain(os.fstat(fd), stat.S_ISREG)
            if opened[:3] != original[:3]:
                raise ValueError("file changed on open")
            result = _digest(fd)
            if _identity(os.fstat(fd)) != opened or file_id() != original:
                raise ValueError("file changed during read")
        if os.listdir(handle) != expected or _plain(directory.lstat(), stat.S_ISDIR) != before:
            raise ValueError("destination changed during inspection")
        return result
