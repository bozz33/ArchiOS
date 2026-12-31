"""Paired gestures on the outer Xvfb display. No cooldown after Escape."""
from pathlib import Path
import subprocess as sp
import os, sys, time, re, zipfile, hashlib

folder = Path(sys.argv[1])
pc = Path(sys.argv[2])
wine = folder/'phys.log'
env = dict(os.environ, DISPLAY=os.environ["INNER"])
expected = zipfile.ZipFile("archive/test.zip").read("alpha.txt")
def now():
    return time.monotonic_ns()//1000000
def x(*args):
    sp.run(["xdotool", *map(str,args)], check=True)
def owner():
    return sp.check_output(["python3","/tmp/gowner.py"],env=env).strip()
def wait_until(predicate):
    deadline=time.monotonic()+4
    while not predicate():
        if time.monotonic()>deadline:
            return False
        time.sleep(.01)
    return True

with (folder/"events").open("w") as out:
    obs=sp.Popen(["/tmp/jobs-x"],stdout=out,env=env)
    try:
        for i in range(1, int(sys.argv[3])+1):
            held = os.getenv("HOLD") and i in (1,2,5)
            for action in ["cancel","copy"]:
                d=folder/f"{i}-{action}"
                d.mkdir()
                if list(Path("pc").iterdir()) or obs.poll() is not None:
                    raise RuntimeError("destination not empty or observer lost")
                offsets=[f.stat().st_size for f in (wine,pc)]
                times=[now()]
                x("mousemove",780,305)
                x("mousemove",645,263)
                time.sleep(.12)
                times.append(now())
                x("mousedown",1)
                time.sleep(.12)
                for pos in (663,715,752,677,624,595,523,467,380,305):
                    x("mousemove",pos,338-pos//10)
                    if held and i!=5 and action=="copy" and pos==595:
                        x("keyup","Escape")
                    time.sleep(.16)
                time.sleep(.3)
                times.append(now())
                if action=="cancel":
                    x("keydown" if held else "key","Escape")
                x("mouseup",1)
                times.append(now())
                if held and i==5 and action=="copy": x("keyup","Escape")
                if not wait_until(lambda: owner()==b"0"):
                    raise RuntimeError("owner retained")
                if action=="copy":
                    wait_until(lambda: (Path("pc/alpha.txt").is_file() and
                                        Path("pc/alpha.txt").read_bytes()==expected))
                times.append(now())
                (d/"times").write_text(" ".join(map(str,times)))
                for p,off,n in zip((wine,pc),offsets,("wine","wayland")):
                    (d/n).write_bytes(p.read_bytes()[off:])
                logs=(d/"wine").read_text(errors="replace")
                dirs=set(re.findall(r"dir=(/tmp/(?:wce-j-[a-z0-9_]{8}/)?wce-zip-\w{6})\n",logs))
                names=list(Path("pc").iterdir())
                if names:
                    if action!="copy" or names!=[Path("pc/alpha.txt")] or names[0].read_bytes()!=expected:
                        raise RuntimeError("substitution")
                    names[0].rename(d/"alpha.txt")
                for name in dirs:
                    directory=Path(name)
                    if directory.parent != Path(os.environ.get("WCE_LAB_ROOT","/tmp")): raise ValueError("root")
                    file=directory/"alpha.txt"
                    if action=="copy" and names and "XdndFinished from" in logs:
                        if directory.is_symlink() or file.is_symlink() or file.read_bytes()!=expected:
                            raise RuntimeError("stage mismatch")
                        file.unlink()
                        directory.rmdir()
                    if directory.exists():
                        raise RuntimeError("stage retained")
                print(d, times, "enter" if "WCE enter target" in logs else "no-enter",names,flush=True)
    finally:
        if os.getenv("HOLD"): x("keyup","Escape")
        obs.terminate()
        obs.wait()
