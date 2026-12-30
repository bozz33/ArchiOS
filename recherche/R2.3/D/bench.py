"""Generate timing-only builds, keeping the C1 probe boundaries."""
from pathlib import Path
import sys
d=Path(sys.argv[1])
p=Path(__file__).resolve().parent.parent/'C1'
probe=(p/'probe.py').read_text().split('edit("event.c"')[0]
for v in ('11','12'):
    for mode in ('slow','fast'):
        w=d/mode/v
        w.mkdir(parents=True,exist_ok=True)
        f=(d.parent/'c1' if mode=='slow' else d)/('window'+v+'.c')
        (w/'window.c').write_bytes(f.read_bytes())
        sys.argv[1]=str(w)
        exec(probe, {})
limits=(p/'limits.py').read_text()
(d/'sweep.py').write_bytes(('from replay import *\n'+limits[limits.index('position("wfm",655)'):limits.index('position("wfm",0)')]).encode())
