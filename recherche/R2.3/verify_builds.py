"""Verify collected module builds, gestures and positive/negative controls."""
from pathlib import Path
import hashlib, json, sys, zipfile

root = Path(sys.argv[1]) if len(sys.argv)>1 else Path("D:/ArchiOS/r23-build")
out = Path(__file__).parent/"evidence"
out.mkdir(exist_ok=True)
expected = hashlib.sha256(b"ArchiOS R2.2\n").hexdigest()


def check(ok, msg):
    if not ok:
        raise ValueError(msg)


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def hashes(f):
    return {Path(n).name:h for h,n in (line.split(None,1) for line in f.read_text().splitlines())}


def inspect(v,m):
    build = root/v
    test = build/("test-"+m)
    input_data = b"ArchiOS distinct input 23\n" if m=="both" else b"ArchiOS R2.2\n"
    other = hashlib.sha256(input_data).hexdigest()
    loaded = hashes(test/"loaded.sha")
    check(set(loaded)=={"ole32.dll","winex11.so","win32u.so"}, "module set")
    if m!="stock":
        check(loaded==hashes(build/m/"sha256"),"runtime mismatch")
        for name,h in loaded.items():
            check(sha(build/m/name)==h,name)
    with zipfile.ZipFile(test/"archive/test.zip") as z:
        actual = {i.filename:hashlib.sha256(z.read(i)).hexdigest() for i in z.infolist()}
        check(len(z.infolist())==len(actual), "duplicate entry")
    check(actual==({"alpha.txt":expected,"input.txt":other} if m in ("inbound","both") else {"alpha.txt":expected}),"final contents")
    check(sha(test/"pc/input.txt")==other and sha(test/"physical/alpha.txt")==expected,"source files")
    pe = hashes(test/"before.sha")
    check(pe["7zFM.exe"]=="ebc4f14a05deb7443a2ca3c8c379b6ae1b0f1a3fe193e00f51e10da6bb3adf3a","7zFM")
    results = dict(loaded=loaded, initial=pe, scenarios={})
    for folder in sorted((test/"runs").iterdir()):
        name = folder.name
        r = json.loads((folder/"record.json").read_text())
        for key,val in r.items():
            if key.endswith(".log"):
                check(sha(folder/key)==val["sha256"], name+key)
        traces = (folder/"extract.txt").read_text().splitlines()
        second = folder/"second.log"
        calls = second.read_bytes().count(b":IDataObject_GetData_Proxy ") if second.exists() else 0
        follow = folder/"follow.json"
        info = json.loads(follow.read_text()) if follow.exists() else {}
        results["scenarios"][name] = dict(time=r["utc"], coords=r["coords"],windows=r["windows"],
            get_data=calls,trace=traces,follow=info,record_sha256=sha(folder/"record.json"))
        if name.endswith("overlay"):
            protected = m in ("safety","both")
            check(any(":DoDragDrop " in line for line in traces),name+" drag")
            check((calls==0)==protected and ("Add to Archive" not in r["windows"])==protected, name+" overlay")
            check(r["before"]==r["after"],name+" directory")
        elif name in ("pc-physical","archive-7z"):
            check(info["sha256"]==(other if name=="pc-physical" else expected) and info["size"]==(len(input_data) if name=="pc-physical" else 13),name+" hash")
            if name=="archive-7z":
                check(calls>0,name+" positive OLE")
        elif name in ("pc-cancel","pc-archive"):
            success = name=="pc-archive"
            check(info["dismissed"] and "Confirm File Copy" in r["windows"],name+" dialog")
            check(info["files"]==({"alpha.txt":expected,"input.txt":other} if success else {"alpha.txt":expected}), name+" contents")
            check(any("accept(%d)"%success in l for l in info["arc.log"][-1:]),name+" effect")
            check(not any("XdndFinished" in l for l in traces) and any("XdndDrop" in l for l in traces),name+" premature reply")
            wire=info["wire.log"]
            check("XdndDrop" in wire[-2] and "XdndFinished" in wire[-1],name+" handshake")
            flag=int(wire[-1].split("data=")[1].split(",")[4],16)
            check(flag==int(success),name+" wrong XDND status")
            if not success:
                check(pe["test.zip"]==info["archive"],name+" cancelled archive")
            if m in ("inbound","both"):
                check(not info["dialog"] and "probe" not in info,name+" native")
            else:
                check(info["dialog"] and info["rc"]==0,name+" fallback")
        else:
            raise ValueError(name)
    check(len(results["scenarios"])==(6 if m in ("inbound","both") else 5),"case count")
    return results


for version in ("11","12"):
    for mode in ("stock","base","safety","inbound","both"):
        if "--partial" in sys.argv and not (root/version/("test-"+mode)/"loaded.sha").exists():
            continue
        result=inspect(version,mode)
        (out/f"{version}-{mode}.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf8")
        print(version,mode,len(result["scenarios"]),"observations verified")
