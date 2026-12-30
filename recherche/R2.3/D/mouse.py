# Derive from C1 for the dedicated lab only. No changes to C1.
from pathlib import Path
import sys
p=Path(sys.argv[1])
s=(p/'gesture.py').read_text()
a=s.index('    xd("key","Down")')
b=s.index('record["owner_after"]',a)
s=s[:a]+'''    if case.endswith("slow"):
        for px in (974,984,999,1010):
            xd("mousemove",px,351)
            time.sleep(.10)
        time.sleep(.25)
        shot("choice")
        xd("mousedown",1)
        time.sleep(.18)
        xd("mouseup",1)
    else:
        xd("mousemove",1010,351,"click",1)
    time.sleep(2)
'''+s[b:]
(Path(sys.argv[2])/'mousegesture.py').write_bytes(s.encode())
s=(p/'outgoing.py').read_text().replace('"gesture.py"','"mousegesture.py"').replace('"second.log","wire.log"','"second.log","wire.log","fox.log"')
(Path(sys.argv[2])/'mousecases.py').write_bytes(s.encode())
