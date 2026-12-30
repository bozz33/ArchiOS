"""Single controlled drag on a private Xvfb display. Keeps test inputs outside the user desktop."""
import ctypes as c, hashlib, json, os, subprocess as sp, sys, time
from pathlib import Path
from PIL import ImageGrab
root=Path(os.environ["RUN"])
case,x1,y1,x2,y2,*logs=sys.argv[1:]
out=root/"runs"/case
out.mkdir(parents=True)
x1,y1,x2,y2=map(int,(x1,y1,x2,y2))
def xd(*args):
    return sp.check_output(["xdotool",*map(str,args)],text=True).strip()
def shot(label):
    ImageGrab.grab(xdisplay=os.environ["DISPLAY"]).save(out/(label+".png"))
def files():
    return {str(p.relative_to(root)):hashlib.sha256(p.read_bytes()).hexdigest() for d in ("pc","xfe","physical","from","wfm","archive","control","target") for p in sorted((root/d).rglob("*")) if p.is_file()}
x=c.CDLL("libX11.so.6")
x.XOpenDisplay.restype=c.c_void_p
display=c.c_void_p(x.XOpenDisplay(None))
if not display: raise RuntimeError("X display")
atom=x.XInternAtom(display,b"XdndSelection",0)
def owner():
    return x.XGetSelectionOwner(display,atom)
start={n:(root/n).stat().st_size for n in logs}
record=dict(case=case,coords=[x1,y1,x2,y2],before=files(),owners=[owner()],utc=time.strftime("%Y-%m-%dT%H:%M:%SZ",time.gmtime()))
shot("before")
xd("mousemove",x1,y1)
time.sleep(.25)
try:
    if "ctrl" in case: xd("keydown","Control_L")
    xd("mousedown",1)
    for t in (.04,.2,.45,.62,.78,.88,1):
        xd("mousemove",round(x1+t*(x2-x1)),round(y1+t*(y2-y1)))
        time.sleep(.16)
        record["owners"].append(owner())
    time.sleep(.4)
    shot("held")
    if case.startswith("escape"): xd("key","Escape"); time.sleep(.5)
finally:
    xd("mouseup",1)
    if "ctrl" in case: time.sleep(.6); xd("keyup","Control_L")
time.sleep(1.2)
if "xfe" in case and "ctrl" not in case and not case.startswith("escape"):
    shot("menu")
    xd("key","Down"); time.sleep(.3); shot("choice"); xd("key","Return"); time.sleep(2)
record["owner_after"]=owner()
shot("after")
record["after"]=files()
record["windows"]=xd("search","--onlyvisible","--name",".+","getwindowname","%@").splitlines()
for name,offset in start.items():
    with (root/name).open("rb") as f:
        f.seek(offset)
        data=f.read()
    (out/name).write_bytes(data)
    record[name]=dict(size=len(data),sha256=hashlib.sha256(data).hexdigest())
(out/"record.json").write_text(json.dumps(record,indent=2)+"\n")
print(case,record["owners"],record["windows"],[k for k,v in record["after"].items() if record["before"].get(k)!=v])
