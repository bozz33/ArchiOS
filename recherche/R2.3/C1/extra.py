"""Additional integration checks on the private display. Use only in the isolated lab."""
from replay import *
import replay

def uri():
    name = "Étude 東京 #% &.txt"
    source = run/"physical"
    (source/"alpha.txt").rename(source/name)
    position("wfm",655)
    position("^pc$",655)
    position("physical",0)
    xd("key","ctrl+r")
    time.sleep(1)
    sp.run(["python3","gesture.py","uri-pc-name","35","123","970","339",
            "phys.log","second.log","wire.log"],check=True,timeout=40)
    (source/name).rename(source/"alpha.txt")
    time.sleep(.5)
    xd("key","ctrl+r")
    if not (run/"pc"/name).is_file():
        raise RuntimeError("missing URI")
    (run/"pc"/name).rename(run/"from"/name)


def controls():
    (run/"pc/physical-pc-key.txt").rename(run/"from/physical-pc-key.txt")
    time.sleep(1)
    replay.data = b"archive only R2.3-C2\n"
    positive("archive-7z","test.zip","wfm",(35,123,933,281),["arc.log","second.log"],"wfm/alpha.7z","alpha.txt")
    positive("pc-physical","^pc$","physical",(953,117,315,229),["phys.log","wire.log"],"physical/input.7z","input.txt")
    archive_input("pc-cancel","Escape")


def close_source():
    position("test.zip",0)
    position("^pc$",655)
    xd("windowactivate",win("test.zip"))
    out = drag("source-close",(953,117,315,230),"arc.log","wire.log")
    dialog=win("^Confirm File Copy$")
    # The display has only laboratory clients. Close the single PCManFM source.
    if not str(run).startswith("/tmp/wce23/") or os.environ["DISPLAY"] not in (":101",":102"):
        raise RuntimeError("wrong desktop")
    xd("windowkill",win("^pc$"))
    time.sleep(1)
    xd("windowactivate",dialog,"mousemove",575,370,"click",1,"key","Escape")
    time.sleep(1)
    xd("windowactivate",win("test.zip"),"key","ctrl+r")
    time.sleep(1)
    shot(out/"result.png")
    result=dict(sourceGone=not windows("^pc$"),closed=not windows("^Confirm File Copy$"),
                target=win("test.zip"),sha=digest((run/"archive/test.zip").read_bytes()))
    (out/"follow.json").write_text(json.dumps(result,indent=2))
    print(result)


if __name__=="__main__":
    for step in sys.argv[1:]:
        {"uri":uri,"controls":controls,"close":close_source}[step]()
