"""Only in a disposable lab with WCE_LAB_CLOSE set on the wfm instance alone."""
from replay import *
from extra import close_source

if not str(run).endswith("/probe") or not str(run).startswith("/tmp/wce23/"):
    raise ValueError(run)
position("wfm",655)
position("physical",0)
time.sleep(.5)
xd("mousemove",35,123,"mousedown",1)
try:
    args=[]
    for x in range(60,1200,8):
        args.extend(("mousemove",x,200+x//8,"sleep",".010"))
    xd(*args)
    xd("key","Escape")
finally:
    xd("mouseup",1)
time.sleep(1)
if windows("Add to Archive"):
    raise RuntimeError("unexpected drop")
position("wfm",0)
position("^pc$",655)
xd("windowactivate",win("wfm"))
out=drag("pending-close",(953,117,315,230),"second.log","wire.log")
time.sleep(1)
shot(out/"result.png")
result=dict(targetGone=not windows("wfm"),files=list(map(str,(run/"wfm").iterdir())))
(out/"follow.json").write_text(json.dumps(result))
print(result,flush=True)
close_source()
