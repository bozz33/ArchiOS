from pathlib import Path
import difflib,sys
d=Path(sys.argv[1])
for v in ('11','12'):
    f=d/(v+'-ole2.c')
    s=f.read_text()
    t=s.replace('  BOOL       xdndHasHDrop;', '  POINT      lastExternalPoint;\n  BOOL       xdndHasHDrop;')
    at='  if (trackerInfo->curTargetHWND != hwndNewTarget &&'
    assert s.count(at)==1
    t=t.replace(at,'''  /* A different desktop window may have been exposed when the native
   * destination vanished. Never retarget a stationary drag to OLE. */
  if (trackerInfo->xdndActive && hwndNewTarget && hwndNewTarget != GetDesktopWindow() &&
      trackerInfo->lastExternalPoint.x == pt.x && trackerInfo->lastExternalPoint.y == pt.y &&
      (trackerInfo->returnValue == S_OK || trackerInfo->returnValue == DRAGDROP_S_DROP))
  {
    TRACE("WCE cancelled stationary XDND to OLE transition\\n");
    trackerInfo->returnValue = DRAGDROP_S_CANCEL;
  }

'''+at)
    at='      trackerInfo->xdndActive = trackerInfo->xdndHasHDrop;'
    t=t.replace(at,'      trackerInfo->lastExternalPoint = pt;\n'+at)
    file='dlls/ole32/ole2.c'
    patch=difflib.unified_diff(s.splitlines(True),t.splitlines(True),'a/'+file,'b/'+file)
    Path(__file__).with_name('0010-'+v+'.patch').write_bytes(''.join(patch).encode())
    (d/(v+'-guard.c')).write_bytes(t.encode())
