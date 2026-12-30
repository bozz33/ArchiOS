"""Replays for the private 1300x820 display started by session.sh."""
import json, os, sys, subprocess as sp, time, hashlib, zipfile
from pathlib import Path
from PIL import ImageGrab

run = Path(os.environ["RUN"])
data = b"ArchiOS R2.2\n"
digest = lambda b: hashlib.sha256(b).hexdigest()
records = run / "runs"


def xd(*args):
    return sp.check_output(["xdotool", *map(str,args)], text=True, timeout=6).strip()


def windows(pattern):
    try:
        return xd("search", "--onlyvisible", "--name", pattern).splitlines()
    except sp.CalledProcessError:
        return []


def win(pattern):
    results = windows(pattern)
    if len(results) != 1:
        raise RuntimeError((pattern, results, xd("search","--onlyvisible","--name",".+","getwindowname","%@")))
    return results[0]


def position(title, x):
    w = win(title)
    xd("windowactivate", w, "windowsize", w, 600 if not x else 620, 580 if not x else 600, "windowmove", w, x, 0)
    time.sleep(.35)


def shot(name):
    ImageGrab.grab(xdisplay=os.environ["DISPLAY"]).save(name)


def drag(case, coords, *logs):
    time.sleep(.5)
    sp.run(["python3","drag.py",case,*map(str,coords),*logs], check=True, timeout=25)
    return records/case


def archive_input(case, key):
    position("test.zip",0)
    position("^pc$",655)
    xd("windowactivate",win("test.zip"))
    out = drag(case, (953,117,315,230),"arc.log","wire.log")
    dialog = win("^Confirm File Copy$")
    xd("windowactivate",dialog)
    time.sleep(.4)
    shot(out/"modal.png")
    xd("key",key)
    time.sleep(2)
    shot(out/"result.png")
    with zipfile.ZipFile(run/"archive/test.zip") as z:
        names = {f:digest(z.read(f)) for f in z.namelist()}
    result = dict(key=key, dialog=windows("^Confirm File Copy$"),files=names,
                  archive=digest((run/"archive/test.zip").read_bytes()))
    if result["dialog"] and key == "Escape":
        cancel = sp.run(["wine","./cancel.exe"],capture_output=True,text=True,timeout=15)
        result.update(probe=cancel.stdout,rc=cancel.returncode)
        time.sleep(.8)
    result["dismissed"] = not windows("^Confirm File Copy$")
    for logfile in ("wire.log","arc.log"):
        lines = (run/logfile).read_text(errors="replace").splitlines()
        result[logfile] = [l for l in lines if ("ClientMessage" in l and ("XdndFinished" in l or "XdndDrop" in l)) or "drag_drop_drop" in l][-6:]
    (out/"follow.json").write_text(json.dumps(result,indent=2))
    print(case,result["dialog"],names,flush=True)


def overlay(title, case, y):
    position("wfm",655)
    position(title,655)
    position("physical",0)
    out = drag(case,(35,y,970,339),"phys.log","second.log","wire.log")
    if windows("^Add to Archive$"):
        xd("windowactivate",win("^Add to Archive$"),"key","Escape")
        time.sleep(.8)
    if windows("^Add to Archive$"):
        raise RuntimeError("unexpected persistent dialog")


def positive(case, source, target, coords, logs, path, member):
    position(target,0 if case == 'pc-physical' else 655)
    position(source,655 if case == 'pc-physical' else 0)
    out = drag(case,coords,*logs)
    dialog = win("^Add to Archive$")
    xd("windowactivate",dialog,"key","Return")
    for i in range(30):
        time.sleep(.3)
        if (run/path).is_file() and not windows("^Add to Archive$"):
            break
    raw = sp.check_output(["wine","./7z.exe","x","-so",str(run/path),member],timeout=20)
    (out/"follow.json").write_text(json.dumps(dict(member=member,sha256=digest(raw),size=len(raw))))
    if raw != (data if member == "alpha.txt" else (run/"from/input.txt").read_bytes()):
        raise RuntimeError("content mismatch")


if __name__ == "__main__":
    for action in sys.argv[1:]:
        print(action,flush=True)
        if action == "layout":
            position("wfm",655)
            position("^pc$",655)
            position("physical",0)
            shot(run/"layout.png")
        elif action == "pc":
            overlay("^pc$","physical-pc-overlay",123)
        elif action == "xfe":
            overlay("^Xfe","physical-xfe-overlay",123)
        elif action == "ole":
            positive("archive-7z","test.zip","wfm",(35,123,933,281),["arc.log","second.log"],"wfm/alpha.7z","alpha.txt")
        elif action == "folder":
            positive("pc-physical","^pc$","physical",(953,117,315,229),["phys.log","wire.log"],"physical/input.7z","input.txt")
        elif action == "cancel":
            archive_input("pc-cancel","Escape")
        elif action == "confirm":
            archive_input("pc-archive","Return")
        else:
            raise ValueError(action)
