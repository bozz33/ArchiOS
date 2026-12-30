from pathlib import Path
import difflib,sys
p=Path(__file__).parent
d=Path(sys.argv[1])
def edit(s,a,b):
    if s.count(a)!=1:raise ValueError(a)
    return s.replace(a,b)
for v in ('11','12'):
    dif=[]
    def emit(f,src,dst):
        dif.extend(difflib.unified_diff(src.splitlines(True),dst.splitlines(True),'a/'+f,'b/'+f))
        (d/'F'/(v+'-'+Path(f).name)).write_bytes(dst.encode())
    src=(d/'E/ole'/(v+'.orig')).read_text()
    src=edit(src,'xdndActive && (hwndNewTarget || trackerInfo->curDragTarget)','xdndActive && ((hwndNewTarget && hwndNewTarget != GetDesktopWindow()) || trackerInfo->curDragTarget)')
    src=edit(src,'else if (!hwndNewTarget)','else if (!hwndNewTarget || hwndNewTarget == GetDesktopWindow())')
    s=edit(src,'#include "shlobj.h"','#include "shlobj.h"\n#include "commctrl.h"')
    s=edit(s,'static BOOL wce_physical_preview( IDataObject *obj )',(p/'name.c.inc').read_text()+'\nstatic BOOL wce_physical_preview( IDataObject *obj, WCHAR *title )')
    s=edit(s,'        GlobalUnlock(stg.hGlobal);','''        if (p[0]==3 && p[1]==112 && p[2]==1 && !p[3] && (p[16]&0x50)==0x50 &&
            GetEnvironmentVariableW(L"WCE_LAB_XDS_DIR",NULL,0)) lab_drag_title(title);
        GlobalUnlock(stg.hGlobal);''')
    s=edit(s,'  TrackerWindowInfo trackerInfo;', '  WCHAR lab_title[260]=L"TrackerWindow";\n  TrackerWindowInfo trackerInfo;')
    s=edit(s,'wce_physical_preview( pDataObject );','wce_physical_preview( pDataObject, lab_title );')
    s=edit(s,'OLEDD_DRAGTRACKERCLASS, L"TrackerWindow"','OLEDD_DRAGTRACKERCLASS, lab_title')
    emit('dlls/ole32/ole2.c',src,s)
    src=(d/'D'/('event'+v+'.c')).read_text()
    s=edit(src,'#include <poll.h>','#include <poll.h>\n#include <sys/stat.h>\n#include <unistd.h>\n#include <fcntl.h>\n#include <stdio.h>')
    a='static void xdnd_send_enter( Display *display, struct xdnd_source_state *src )'
    s=edit(s,a,(p/'xds.c.inc').read_text()+'\n'+a)
    s=edit(s,'    e.data.l[2] = x11drv_atom(text_uri_list);','''    e.data.l[2] = lab_offer(display,src);
    XChangeProperty(display,src->src_win,x11drv_atom(XdndTypeList),XA_ATOM,32,PropModeReplace,
                    (unsigned char *)&e.data.l[2],1);''')
    s=edit(s,'    else if (event->target == x11drv_atom(text_uri_list))','''    else if (getenv("WCE_LAB_XDS_DIR") && event->target==XInternAtom(display,"XdndDirectSave0",False))
    {
        unsigned char status=lab_save(display,&data->xdnd_src,event->target) ? 'S' : 'E';
        TRACE_(xdnd)("WCE XDS reply %c\\n",status);
        XChangeProperty(display,event->requestor,rprop,event->target,8,PropModeReplace,&status,1);
    }
    else if (event->target == x11drv_atom(text_uri_list))''')
    emit('dlls/winex11.drv/event.c',src,s)
    (p/('0009-'+v+'.patch')).write_bytes(''.join(dif).encode())
