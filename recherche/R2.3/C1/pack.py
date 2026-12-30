"""Export the exact laboratory changes relative to variants 0001 through 0004."""
import difflib, hashlib, json, subprocess, tempfile
from pathlib import Path

here=Path(__file__).resolve().parent
d=Path("D:/ArchiOS/r23-build/c1")
report={}
for v,tag in (("11","wine-11.0"),("12","wine-12.0-rc3")):
    prior,after=d/("orig"+v),d/("edit"+v)
    dest=here/tag
    dest.mkdir(exist_ok=True)
    chunks=[]
    for f in sorted(p for p in prior.rglob("*") if p.is_file()):
        path=f.relative_to(prior).as_posix()
        before=f.read_bytes().decode().splitlines(True)
        current=(after/path).read_bytes().decode().splitlines(True)
        if before==current:
            raise ValueError(path)
        chunks.append("diff --git a/"+path+" b/"+path+"\n")
        chunks.extend(difflib.unified_diff(before,current,"a/"+path,"b/"+path))
    patch=dest/"0005-outbound-xdnd.patch"
    patch.write_bytes("".join(chunks).encode())
    patches=[next(folder.glob(num+"-*.patch")) for num,folder in (
        ("0001",here),("0002",here.parent/"experimental"/tag),
        ("0003",here),("0004",here.parent/"experimental"/tag),("0005",dest))]
    audit=json.loads((here.parent/"audit.json").read_text())[tag]["files"]
    with tempfile.TemporaryDirectory() as tmp:
        for path,h in audit.items():
            b=(Path("D:/ArchiOS/r23-audit")/tag/path).read_bytes()
            if hashlib.sha256(b).hexdigest()!=h: raise ValueError(path)
            f=Path(tmp)/path
            f.parent.mkdir(exist_ok=True,parents=True)
            f.write_bytes(b)
        for p in patches:
            subprocess.run(["git","-c","core.autocrlf=false","apply",str(p)],cwd=tmp,check=True)
        report[tag]={}
        for path in audit:
            f=Path(tmp)/path
            if (after/path).exists() and f.read_bytes()!=(after/path).read_bytes():
                raise ValueError(path)
            report[tag][path]=hashlib.sha256(f.read_bytes()).hexdigest()
        (dest/"source.sha256").write_bytes("".join(f"{h}  {p}\n" for p,h in report[tag].items()).encode())
        print(tag, sum(l.startswith("diff --git ") for l in chunks), "changed files, full patch series applied")

