"""Generate instrumentation for disposable Xvfb only. Never included in 0005."""
from pathlib import Path
import sys
p=Path(sys.argv[1])
def edit(name,a,b):
    f=p/name
    s=f.read_text()
    if s.count(a)!=1: raise ValueError(a)
    f.write_bytes(s.replace(a,b).encode())

edit("window.c",'#include "wine/debug.h"','#include "wine/debug.h"\n#include <time.h>')
edit("window.c",'    root_pt = virtual_screen_to_root( pt->x, pt->y );','''    struct timespec start, end;
    clock_gettime(CLOCK_MONOTONIC, &start);
    root_pt = virtual_screen_to_root( pt->x, pt->y );''')
edit("window.c",'    if (X11DRV_check_error()) return FALSE;\n    return ok;',r'''    if (X11DRV_check_error()) return FALSE;
    clock_gettime(CLOCK_MONOTONIC, &end);
    fprintf(stderr,"PROBE target=%d ns=%ld\n",ok,(long)((end.tv_sec-start.tv_sec)*1000000000L+end.tv_nsec-start.tv_nsec));
    return ok;''')
edit("event.c",'    return (event->error_code == BadWindow);',r'''    if (event->error_code == BadWindow) fprintf(stderr,"PROBE BadWindow request=%u\n",event->request_code);
    return (event->error_code == BadWindow);''')
edit("event.c",'    if (!NtUserPostMessage( hwnd, WM_X11DRV_XDND_DROP, 0, 0 ))',r'''    /* Lab only. Post close ahead of the deferred drop on a clean private desktop. */
    if (getenv("WCE_LAB_CLOSE") && hwnd)
        fprintf(stderr,"PROBE posted close=%d\n",NtUserPostMessage(hwnd, WM_CLOSE, 0, 0));
    if (!NtUserPostMessage( hwnd, WM_X11DRV_XDND_DROP, 0, 0 ))''')
edit("event.c",'    if (hwnd && data->xdnd_drop.hwnd != hwnd) return;',r'''    if (hwnd && data->xdnd_drop.hwnd != hwnd) return;
    fprintf(stderr,"PROBE cancelled pending hwnd=%p\n",hwnd);''')
edit("event.c",'    effect = drag_drop_drop( pending.hwnd );',r'''    fprintf(stderr,"PROBE dispatch\n");
    effect = drag_drop_drop( pending.hwnd );''')
