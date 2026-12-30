"""Generate experimental variants outside the source trees. No compilation."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile

root = Path("D:/ArchiOS")
audit = json.loads(Path("audit.json").read_text())
patches = sorted((root/"r23/patches").glob("000[1234]-*.patch"))
assertions = {}
for patch in patches:
    if hashlib.sha256(patch.read_bytes()).hexdigest() != audit["patches"][patch.name]:
        raise ValueError(patch)

for tag, abi, private in (("wine-11.0", 108, 230011), ("wine-12.0-rc3", 111, 230012)):
    directory = Path("experimental") / tag
    directory.mkdir(exist_ok=True, parents=True)
    series = []
    for patch in patches:
        text = patch.read_text(encoding="utf8")
        if patch.name.startswith("0002"):
            if text.count("+    XFlush( display );") != 2:
                raise ValueError("unexpected error handling")
            text = text.replace("+    XFlush( display );", "+    XSync( display, False );")
        elif patch.name.startswith("0004"):
            text = text.replace("-#define WINE_GDI_DRIVER_VERSION 110", f"-#define WINE_GDI_DRIVER_VERSION {abi}")
            text = text.replace("+#define WINE_GDI_DRIVER_VERSION 111", f"+#define WINE_GDI_DRIVER_VERSION {private}")
            if abi == 108:
                text = text.replace(" VER_OLESELFREGISTER = 1", " SOURCES = " + chr(92))
                text = text.replace("GET_X_LPARAM(wparam)", "(short)LOWORD(wparam)")
                text = text.replace("GET_Y_LPARAM(wparam)", "(short)HIWORD(wparam)")
        else:
            series.append(patch)
            continue
        dest = directory / patch.name
        dest.write_bytes(text.encode("utf8"))
        series.append(dest.resolve())
    with tempfile.TemporaryDirectory() as tmp:
        for name, expected in audit[tag]["files"].items():
            raw = (root/"r23-audit"/tag/name).read_bytes()
            if hashlib.sha256(raw).hexdigest() != expected:
                raise ValueError(name)
            path = Path(tmp)/name
            path.parent.mkdir(exist_ok=True, parents=True)
            path.write_bytes(raw)
        for patch in series:
            subprocess.run(["git","-c","core.autocrlf=false","apply","--check",str(patch)], cwd=tmp, check=True)
        for patch in series:
            subprocess.run(["git","-c","core.autocrlf=false","apply",str(patch)], cwd=tmp, check=True)
        for patch in reversed(series):
            subprocess.run(["git","-c","core.autocrlf=false","apply","-R",str(patch)], cwd=tmp, check=True)
        for name, expected in audit[tag]["files"].items():
            if hashlib.sha256((Path(tmp)/name).read_bytes()).hexdigest() != expected:
                raise ValueError(name)
        print(tag, "isolated + series + reverse OK")
        assertions[tag] = {p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in series}
Path("experimental/verified.json").write_text(json.dumps(assertions,indent=2)+"\n")

