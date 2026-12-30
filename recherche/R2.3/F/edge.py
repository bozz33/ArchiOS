"""Private laboratory display, after initialisation of the E/F fixture."""
from replay import position, run, sp, time, windows, xd, win
from pathlib import Path
import os, sys, hashlib
if os.environ.get("DISPLAY") not in (":101",":102") or not str(run).startswith("/tmp/wce23/") or not run.name.endswith("-edge"):
    raise RuntimeError("wrong display")
def drag(case,receiver):
    position("wfm",655)
    position(receiver,655)
    position("test.zip",0)
    time.sleep(.5)
    sp.run(["python3","gesture.py",case,"35","123","970","339",
            "arc.log","second.log","wire.log"],check=True,timeout=40)
    if windows("^Add to Archive$"): raise RuntimeError("ghost")
drag("escape-pc-virtual","^pc$")
dest=run/"pc/alpha.txt"
with dest.open("xb") as f:f.write(b"do not overwrite\n")
drag("virtual-pc-conflict","^pc$")
if dest.read_bytes()!=b"do not overwrite\n": raise RuntimeError("overwrite")
dest.rename(run/"from/existing.txt")
time.sleep(.7)
position("wfm",655)
position("^Xfe",655)
position("test.zip",0)
time.sleep(.5)
# Terminate only the disposable Xfe test window on the private server.
target=win("^Xfe")
offset=(run/"arc.log").stat().st_size
xd("mousemove",35,123,"mousedown",1)
try:
    for x in (65,200,445,660,821,970):
        xd("mousemove",x,339 if x>600 else 160)
        time.sleep(.2)
    time.sleep(.35)
    xd("windowkill",target)
    time.sleep(.5)
finally:
    xd("mouseup",1)
time.sleep(2)
if windows("^Xfe") or windows("^Add to Archive$") or not windows("test.zip"): raise RuntimeError("window state")
(run/"close-target.log").write_bytes((run/"arc.log").read_bytes()[offset:])
if list((run/"xfe").iterdir()) or list((run/"wfm").iterdir()):raise RuntimeError("unexpected copy")
drag("virtual-pc-recover","^pc$")
if dest.read_bytes()!=b"archive only R2.3-C2\n":raise RuntimeError("recovery")
dest.rename(run/"from/recover.txt")
time.sleep(1)
