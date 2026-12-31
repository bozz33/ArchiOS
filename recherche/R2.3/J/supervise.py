"""One private root per isolated 7zFM bench, never scan /tmp for stale data."""
import os
import re
import stat
import subprocess
import sys
import tempfile
from pathlib import Path


def clean(root, identity, expected):
    flags = os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW
    fd = os.open(root,flags)
    try:
        st=os.fstat(fd)
        if not os.path.samestat(st,identity) or st.st_uid!=os.getuid() or stat.S_IMODE(st.st_mode)!=0o700:
            raise ValueError("root changed")
        for item in os.listdir(fd):
            if not re.fullmatch(r"wce-zip-[a-zA-Z0-9]{6}",item):
                raise ValueError("unexpected directory")
            sub=os.open(item,flags,dir_fd=fd)
            try:
                st=os.fstat(sub)
                if st.st_uid!=os.getuid() or stat.S_IMODE(st.st_mode)!=0o700:
                    raise ValueError("unsafe directory")
                entries=os.listdir(sub)
                if entries:
                    if entries!=["alpha.txt"]:
                        raise ValueError("unexpected content")
                    f=os.open("alpha.txt",os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK,dir_fd=sub)
                    try:
                        attr=os.fstat(f)
                        if (not stat.S_ISREG(attr.st_mode) or attr.st_nlink!=1 or attr.st_uid!=os.getuid()
                            or attr.st_size!=len(expected) or os.read(f,len(expected)+1)!=expected or
                            not os.path.samestat(attr,os.stat("alpha.txt",dir_fd=sub,follow_symlinks=False))):
                            raise ValueError("unknown fixture")
                        os.unlink("alpha.txt",dir_fd=sub)
                    finally:
                        os.close(f)
                if not os.path.samestat(st,os.stat(item,dir_fd=fd,follow_symlinks=False)):
                    raise ValueError("directory changed")
                os.rmdir(item,dir_fd=fd)
            finally:
                os.close(sub)
    finally:
        os.close(fd)
    if not os.path.samestat(root.lstat(),identity):
        raise ValueError("root changed")
    root.rmdir()


if __name__=="__main__":
    root=Path(tempfile.mkdtemp(prefix="wce-j-",dir="/tmp"))
    identity=root.lstat()
    print("private",root,flush=True)
    result=subprocess.run(sys.argv[1:],env=dict(os.environ,WCE_LAB_ROOT=str(root)))
    # Never remove data still in transit. Reap empty roots only on a live bench.
    if not list(root.iterdir()):
        clean(root,identity,b"archive only R2.3-C2\n")
        print("empty root removed",flush=True)
    else:
        raise RuntimeError("retained for offline inspection: "+str(root))
    sys.exit(result.returncode)
