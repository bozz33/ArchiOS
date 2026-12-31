"""Audit the I1 bench, including expected refusals and short-delay failure."""
import hashlib
import json
import re
import sys
from pathlib import Path
from zipfile import ZipFile


def check(value, case):
    if not value:
        raise ValueError(str(case))


def text(p):
    return p.read_text(encoding="utf8", errors="replace")


def sha(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()


def hashes(p):
    return {Path(n).name: h for h,n in (l.split(None,1) for l in text(p).splitlines())}


def verify(root):
    lab = root/"I/mutterI"
    with ZipFile(lab/"archive/test.zip") as archive:
        member = archive.read("alpha.txt")
    check(member == b"archive only R2.3-C2\n", "archive")
    zipped = hashlib.sha256(member).hexdigest()
    files = {"alpha.txt": b"ArchiOS R2.2\n", "beta.txt": b"Second file after cancel\n"}
    for name, content in files.items():
        check((lab/"pair"/name).read_bytes() == content, name)
    seen = set()
    report = {}
    for v in ("11","12"):
        build = root/v/"i1"
        mods = hashes(build/"sha256")
        check(len(mods)==4 and all(sha(build/n)==h for n,h in mods.items()), v)
        for mode in ("stock","fixed"):
            for kind in ("zip","pair"):
                spec = f"{mode}-i1-{v}-{kind}"
                folder = lab/spec
                data = folder/"data"
                library = "/tmp/hfm/fixed/" if mode=="fixed" else "/usr/lib/x86_64-linux-gnu/"
                check(library+"libfm-gtk3" in text(folder/"maps") and
                      text(folder/"end").strip()=="alive" and hashes(data/"maps.sha")==mods, spec)
                actions = ["cancel","beta-after"]
                if kind=="zip":
                    actions = ["cancel","copy"] if mode=="fixed" else ["copy"]
                elif mode=="fixed":
                    actions += ["copy","beta-first","repeat-cancel","beta-repeat"]
                cases = {}
                report[spec] = dict(modules=mods, cases=cases)
                for gen, action in enumerate(actions,1):
                    d = data/action
                    wine, way = text(d/"wine.log"), text(d/"wayland.log")
                    got = {p.name:sha(p) for p in d.glob("*.txt")}
                    check(text(d/"owner").strip()=="0" and wine.count("WCE early QueryGetData 1")==1 and
                          re.findall(r"WCE generation=(\d+)",wine)==[str(gen)] and
                          "WCE input relay" in wine and re.search(r"wl_data_device#\d+\.enter\(",way), d)
                    row = cases[action] = dict(wine=sha(d/"wine.log"), wayland=sha(d/"wayland.log"),
                                               generation=gen, files=got, owner_after_1s=0)
                    blocked = kind=="pair" and mode=="stock" and action=="beta-after"
                    cancel = action.endswith("cancel")
                    check(way.count('.receive("text/uri-list"')==int(not blocked),d)
                    if kind=="zip":
                        dirs = set(re.findall(r"WCE staged URI generation=\d+ dir=(/tmp/wce-zip-\w+)",wine))
                        check(len(dirs)==1 and not seen.intersection(dirs),d)
                        seen.update(dirs)
                        check("physical=0" in wine and not text(d/"staged-hover") and
                              "WCE GetData request drop=0" not in wine,d)
                        check(text(d/"clean").strip()=="absent",d)
                        if not cancel:
                            order = ["WCE early QueryGetData 1",'target "TARGETS"', "WCE enter target",
                                     'target "text/uri-list"', "WCE staged URI","WCE release generation",
                                     "WCE GetData request drop=1","WCE staged ready","WCE drop target",
                                     "XdndFinished from"]
                            positions = [wine.index(step) for step in order]
                            check(positions==sorted(positions) and wine.count("WCE GetData request")==1 and
                                  re.search(r"XdndStatus from \w+ accepted=1",wine[:positions[5]]),d)
                        else:
                            check("WCE GetData request" not in wine and "WCE release" not in wine,d)
                    else:
                        check("physical=1" in wine and "WCE staged" not in wine and
                              wine.count("WCE GetData request drop=0")==int(not blocked),d)
                    if cancel or blocked:
                        check(not got and "WCE leave" in wine and "WCE drop target" not in wine and
                              ".drop()" not in way and ("WCE blocked relay drop" in wine)==blocked,d)
                        row["result"] = "cancel" if cancel else "blocked"
                    else:
                        name = "beta.txt" if action.startswith("beta") else "alpha.txt"
                        digest = zipped if kind=="zip" else sha(lab/"pair"/name)
                        check(got=={name:digest} and ".drop()" in way and ".finish()" in way and
                              re.search(r"XdndFinished from \w+ accepted=1 effect=0x1",wine),d)
                        row["result"]="copy"
                print(spec, [c["result"] for c in cases.values()])
    short = lab/"short-delay/data/copy"
    log = text(short/"wine.log")
    check("WCE early owner" in log and "WCE enter target" not in log and
          not list(short.glob("*.txt")) and text(short/"owner").strip()=="0",short)
    report["short-delay"] = dict(result="no enter",wine=sha(short/"wine.log"))
    return report


if __name__=="__main__":
    result = verify(Path(sys.argv[1]))
    Path(__file__).with_name("verified.json").write_bytes((json.dumps(result,indent=2)+"\n").encode())
