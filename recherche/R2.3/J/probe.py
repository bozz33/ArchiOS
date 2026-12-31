from pathlib import Path
import sys
root=Path(sys.argv[1])
for v in ("11","12"):
    old=(root/f"I/{v}-ole2.c").read_text(encoding="utf8")
    a="  /* A different desktop window may have been exposed"
    assert old.count(a)==1
    s=old.replace(a,r'''  TRACE("WCE continue hr=%lx keys=%lx esc=%d pos=%ld,%ld active=%d hwnd=%p\n",
        trackerInfo->returnValue, trackerInfo->dwKeyState, trackerInfo->escPressed, pt.x, pt.y,
        trackerInfo->xdndActive, hwndNewTarget);
'''+a)
    s=s.replace('      if (trackerInfo->trackingDone) break;',r'''      if (trackerInfo->trackingDone) break;
      TRACE("WCE dispatch msg=%x wp=%Ix\n",uMsg,wParam);''')
    (root/f"J/{v}-ole2.c").write_bytes(s.encode())
    (root/f"J/{v}-event.c").write_bytes((root/f"I/{v}-event.c").read_bytes())
