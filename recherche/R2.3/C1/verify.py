"""Read the local X11 runs. Only emit evidence for scenarios actually observed."""
import hashlib, json, re, sys, zipfile
from pathlib import Path
from urllib.parse import unquote

root=Path(sys.argv[1]) if len(sys.argv)>1 else Path('D:/ArchiOS/r23-build')
out=Path(__file__).resolve().parent/'evidence'
out.mkdir(exist_ok=True)
sha=lambda b:hashlib.sha256(b).hexdigest()
physical=sha(b"ArchiOS R2.2\n")
member=sha(b"archive only R2.3-C2\n")
incoming=sha(b"ArchiOS distinct input 23\n")
special="Étude 東京 #% &.txt"


def require(ok, why):
    if not ok:
        raise ValueError(why)


def hashes(file):
    return {Path(n).name:h for h,n in (l.split(None,1) for l in file.read_text().splitlines())}


def inspect(v,mode):
    d=root/v/("test-c1d-"+mode)
    build=root/v/"c1d"
    loaded=hashes(d/"loaded.sha")
    require(loaded==hashes(build/"sha256") and set(loaded)=={"user32.dll","win32u.so","winex11.so","ole32.dll"},"modules")
    for name,h in loaded.items():
        require(sha((build/name).read_bytes())==h,name)
    start=hashes(d/"before.sha")
    require(start["7zFM.exe"]=="ebc4f14a05deb7443a2ca3c8c379b6ae1b0f1a3fe193e00f51e10da6bb3adf3a","PE")
    if mode=="trace": require(sha((d/"archive/test.zip").read_bytes())==start["test.zip"],"archive changed")
    with zipfile.ZipFile(d/"archive/test.zip") as z:
        require(sha(z.read("alpha.txt"))==member,"wrong virtual data")
        if mode=="key": require(sha(z.read("input.txt"))==incoming,"wrong added data")
    require(sha((d/"physical/alpha.txt").read_bytes())==physical,"missing source")
    evidence={"loaded":loaded,"pe":start,"gestures":{}}
    for case in sorted((d/"runs").iterdir()):
        name=case.name
        record=json.loads((case/"record.json").read_text())
        for f,spec in record.items():
            if f.endswith(".log"):
                require(sha((case/f).read_bytes())==spec["sha256"],name+f)
        result={"utc":record["utc"],"record":sha((case/"record.json").read_bytes())}
        evidence["gestures"][name]=result
        follow=case/"follow.json"
        if follow.exists():
            result["follow"]=json.loads(follow.read_text())
        if "owner_after" not in record or name=="uri-pc":
            continue
        virtual=name.startswith("virtual")
        log=(case/("arc.log" if virtual else "phys.log")).read_text(errors="replace")
        result["events"]=[s for s in log.splitlines() if "WCE " in s or "XdndFinished from" in s]
        require(any(record["owners"]) and record["owner_after"]==0,name+" selection")
        require(":DoDragDrop " in log and "WCE enter" in log,name+" drag")
        require(b"IDataObject_GetData_Proxy" not in (case/"second.log").read_bytes()
                and "Add to Archive" not in record["windows"],name+" hidden target")
        if virtual:
            require("physical=0" in log and "WCE GetData request drop=0" not in log,name+" early retrieval")
        if name.startswith("escape") or name=="virtual-pc-key":
            require("WCE leave" in log and "WCE drop target" not in log and record["before"]==record["after"],name)
            if virtual:
                wire=(case/"wire.log").read_bytes()
                require(b"ConvertSelection" in wire and b"XdndLeave" in wire and "WCE GetData" not in log,name)
            result["status"]="preview refused" if virtual else "cancelled"
            continue
        kind="xfe" if "-xfe-" in name else "pc"
        path=kind+"/"+(special if name=="uri-pc-name" else "alpha.txt")
        require(path not in record["before"],name+" stale")
        if name.endswith(("-1","-2")):
            require("accepted=0" in log.split("XdndFinished from")[-1] and path not in record["after"],name)
            result["status"]="mouse refusal"
            continue
        require(re.findall(r"XdndFinished from .*?accepted=(\d)",log)==["1"],name+" completion")
        require(record["after"].get(path)==(member if virtual else physical),name+" sha")
        require(log.count("WCE GetData request")==1,name+" count")
        if virtual:
            require(log.index("WCE drop target")<log.index("WCE request drop=1")<log.index("WCE GetData request drop=1")<log.index("XdndFinished from"),name+" order")
        if name=="uri-pc-name":
            raw=next(l for l in (case/"wire.log").read_text(errors="replace").splitlines()
                     if "Reply to GetProperty" in l and "uri-list" in l and "data=0x" in l)
            uri=bytes(int(b,16) for b in re.findall("0x(..)",raw.split("data=")[1])).decode("ascii")
            require(uri.startswith("file:///") and "%2f" not in uri.lower() and unquote(uri).endswith("/"+special+"\r\n"),uri)
            result["uri"]=uri
        result.update(status="copy",digest=record["after"][path])
    cases=evidence["gestures"]
    if mode=="key":
        cancel=cases["pc-cancel"]["follow"]
        require(not cancel["dialog"] and "probe" not in cancel and cancel["archive"]==start["test.zip"],"cancel")
        require(cases["pc-archive"]["follow"]["files"]=={"alpha.txt":member,"input.txt":incoming},"confirm")
    require(all(n in cases for n in ("escape-pc","escape-xfe","virtual-pc-key","uri-pc-name",
        "physical-pc-key","physical-xfe-key","physical-xfe-key2","virtual-xfe-key","virtual-xfe-key2")),"coverage")
    for n,h in [("archive-7z",member),("pc-physical",incoming)]:
        require(cases[n]["follow"]["sha256"]==h,n)
    if mode=="trace":
        info=cases["source-close"]["follow"]
        require(info["closed"] and info["sourceGone"] and info["sha"]==start["test.zip"],"source close")
        info=cases["double-next"]["follow"]
        wire=(d/"runs/double-next/wire.log").read_bytes()
        require(info["after"]==[info["dialog"]] and not info["remaining"] and info["sha"]==start["test.zip"]
                and b"XdndEnter" in wire and b"XdndDrop" not in wire,"overlap")
    (out/f"{v}-{mode}.json").write_text(json.dumps(evidence,indent=2)+"\n",encoding="utf8")
    print(v,mode,[c for c,r in cases.items() if r.get("status")=="copy"])


for v in ("11","12"):
    for m in (sys.argv[2:] or ("trace","key")):
        inspect(v,m)
