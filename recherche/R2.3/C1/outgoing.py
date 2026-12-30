"""Private R2.3 Xvfb display only. Run from /tmp/zipcase with replay.py."""
from replay import position, run, sp, time, windows
import sys

for name in sys.argv[1:]:
    virtual = name.startswith("virtual")
    case = name.split("-")[1]
    position("wfm",655)
    position("^pc$" if case == "pc" else "^Xfe",655)
    position("test.zip" if virtual else "physical",0)
    time.sleep(.5)
    sp.run(["python3","gesture.py",name,"35","123","970","339",
            "arc.log" if virtual else "phys.log","second.log","wire.log"],check=True,timeout=40)
    if windows("^Add to Archive$"):
        raise RuntimeError("hidden Wine destination received data")
    dest=run/case/"alpha.txt"
    if dest.exists():
        preserved=dest.with_name(name+".txt")
        if preserved.exists():
            raise FileExistsError(preserved)
        dest.rename(preserved)
        time.sleep(.8)
