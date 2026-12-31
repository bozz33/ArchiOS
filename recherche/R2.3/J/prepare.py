"""Prepare launchers from the existing H scripts on the isolated lab host."""
from pathlib import Path
import sys

here=Path(__file__).resolve().parent
out=Path(sys.argv[1])
display=int(sys.argv[2])
zip_script=(here.parent/"H/zip.sh").read_text(encoding="utf8")
zip_script=zip_script.replace("mutterH","mutterJ").replace("DISPLAY=:0 ",f"DISPLAY=:{display} ")
(out/"jzip.sh").write_bytes(zip_script.encode())
for script in ("series","supervise"):
    (out/f"j{script}.py").write_bytes((here/f"{script}.py").read_bytes())
for variant in ("i1","j0","j1t","j2b"):
    matrix=(here.parent/"H/matrix.sh").read_text(encoding="utf8")
    entry="bash" if variant in ("i1","j0") else "python3 /tmp/jsupervise.py bash"
    matrix=matrix.replace("bash /tmp/hsafe.sh",f"{entry} /tmp/{variant}run.sh")
    run=(here/"run.sh").read_text(encoding="utf8").replace(" i1 ",f" {variant} ").replace("-i1-",f"-{variant}-")
    (out/f"{variant}run.sh").write_bytes(run.encode())
    (out/f"{variant}matrix.sh").write_bytes(matrix.encode())
