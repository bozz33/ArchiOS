"""Offline audit of the paired drag runs. Keep negative trials in the report."""
import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path


def check(ok, label):
    if not ok:
        raise ValueError(label)


def read(p):
    return p.read_text(errors="replace",encoding="utf8")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def manifest(p):
    return {Path(name).name:h for h,name in (line.split(None,1) for line in read(p).splitlines())}


def audit(root,lab,spec,variant,v,count,digest):
    case=lab/spec
    d=case/"data"
    modules=manifest(root/v/variant/"sha256")
    check(len(modules)==4 and modules==manifest(d/"maps.sha"),spec)
    check(all(sha(root/v/variant/n)==h for n,h in modules.items()),spec)
    check("libfm-gtk3" in read(case/"maps") and "/tmp/hfm/fixed" in read(case/"maps")
          and read(case/"end").strip()=="alive",spec)
    lines=read(d/"events").splitlines()
    seen=set()
    dirs=set()
    rows=[]
    generation=0
    pairs=0
    for i in range(1,count+1):
        for action in ("cancel","copy"):
            p=d/f"{i}-{action}"
            times=list(map(int,read(p/"times").split()))
            wine=read(p/"wine")
            wl=read(p/"wayland")
            events=[s for s in lines if times[0]<=int(s.split()[0])<=times[-1]]
            owners=[s.split()[2] for s in events if " owner " in s]
            check(len(owners)==2 and owners[0]!="0" and owners[1]=="0" and owners[0] not in seen,p)
            seen.add(owners[0])
            check(f"WCE early owner {owners[0]}" in wine and wine.count("WCE early QueryGetData 1")==1,p)
            check('target "TARGETS"' in wine,p)
            files={f.name:sha(f) for f in p.glob("*.txt")}
            row=dict(action=action,owner=owners[0],wine=sha(p/"wine"),wayland=sha(p/"wayland"),
                     escape=re.findall(r"WCE Escape previous=(\d)",wine))
            if action=="cancel":
                release=times[3]
            else:
                row["restart_ms"]=times[1]-release
            entered=re.findall(r"WCE generation=(\d+) owner=(\w+) target=(\w+)",wine)
            if entered:
                generation+=1
                check(len(entered)==1 and entered[0][:2]==(str(generation),owners[0]),p)
                relay=entered[0][2]
                check(any(" geometry "+relay+" 470x587" in s for s in events),p)
                check(wl.count('.receive("text/uri-list"')==1,p)
                paths=set(re.findall(r"WCE staged URI generation=\d+ dir=(\S+)",wine))
                check(len(paths)==1 and not paths.intersection(dirs),p)
                dirs.update(paths)
                row["relay"]=relay
            if files:
                check(action=="copy" and entered and files=={"alpha.txt":digest},p)
                check(wine.count("WCE GetData request")==1 and
                      wine.index("WCE release generation")<wine.index("WCE GetData request drop=1")<
                      wine.index("WCE staged ready")<wine.index("WCE drop target")<wine.index("XdndFinished from"),p)
                check(".finish()" in wl and ".drop()" in wl and
                      re.search(r"XdndFinished from \w+ accepted=1 effect=0x1",wine),p)
                row["result"]="copy"
                pairs+=int(rows[-1]["result"]=="cancel")
            else:
                check("WCE GetData request" not in wine and "WCE drop target" not in wine and
                      ".drop()" not in wl,p)
                if entered:
                    check("WCE leave" in wine,p)
                    if action=="copy":
                        check(variant=="j2b" and i==5 and "WCE Escape held at release" in wine,p)
                    row["result"]="cancel"
                else:
                    check("WCE enter target" not in wine,p)
                    row["result"]="no-enter"
                    row["escape_seen"]="hr=40101 keys=1 esc=1" in wine
            if variant=="j2b":
                if action=="cancel":
                    check(row["result"]=="cancel" and "0" in row["escape"],p)
                elif i==5:
                    check(row["result"]=="cancel" and "WCE Escape held at release" in wine,p)
                    row["result"]="held-cancel"
                else:
                    check(row["result"]=="copy",p)
                    if i<=2:
                        check("WCE inherited Escape repeat" in wine and "1" in row["escape"],p)
            if spec=="held/held11" and action=="copy":
                check(row["result"]=="no-enter" and row["escape"]==["1"] and row["escape_seen"],p)
            rows.append(row)
    attempts=count-int(variant=="j2b")
    print(spec, pairs, "/", attempts, [r["result"] for r in rows])
    return dict(pairs=pairs,copy_attempts=attempts,total=count,events=sha(d/"events"),modules=modules,gestures=rows)


def verify(root):
    lab=root/"J/mutterJ"
    member=zipfile.ZipFile(lab/"archive/test.zip").read("alpha.txt")
    check(member==b"archive only R2.3-C2\n","fixture")
    digest=hashlib.sha256(member).hexdigest()
    result={"sha256":digest}
    for version,n in (("i1",3),("j0",4),("j1t",5)):
        for v in ("11","12"):
            spec=f"fixed-{version}-{v}-zip"
            result[spec]=audit(root,lab,spec,version,v,n,digest)
    result["held-control"]=audit(root,lab,"held/held11","j1t","11",2,digest)
    for v in ("11","12"):
        spec=f"fixed-j2b-{v}-zip"
        result[spec]=audit(root,lab,spec,"j2b",v,5,digest)
    return result


if __name__=="__main__":
    result=verify(Path(sys.argv[1]))
    Path(__file__).with_name("verified.json").write_bytes((json.dumps(result,indent=2)+"\n").encode())
