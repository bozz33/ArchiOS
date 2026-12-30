"""Apply experimental variables independently on top of the F2 files."""
from pathlib import Path
import difflib,sys
root=Path(sys.argv[1])
out=Path(__file__).parent
def sub(s,a,b):
    if s.count(a)!=1:raise ValueError(a)
    return s.replace(a,b)
for v in ('11','12'):
    edits=[]
    def emit(path,s,t):
        edits.extend(difflib.unified_diff(s.splitlines(True),t.splitlines(True),'a/'+path,'b/'+path))
        (root/(v+'-'+Path(path).name)).write_bytes(t.encode())
    path='dlls/ole32/ole2.c'
    s=(root/('replayF'+v)/path).read_text()
    t=sub(s,'  WCHAR lab_title[260]', '  BOOL lab_early = GetEnvironmentVariableW(L"WCE_EARLY_SELECTION", NULL, 0) != 0;\n  WCHAR lab_title[260]')
    t=sub(t,'    SetCapture(hwndTrackWindow);','''    SetCapture(hwndTrackWindow);
    /* The compositor observes owner changes while the source has pointer focus. */
    if (lab_early && (dwOKEffect & DROPEFFECT_COPY))
    {
        FORMATETC fmt = {CF_HDROP, NULL, DVASPECT_CONTENT, -1, TYMED_HGLOBAL};
        trackerInfo.xdndQueried = TRUE;
        trackerInfo.xdndHasHDrop = IDataObject_QueryGetData(pDataObject, &fmt) == S_OK;
        TRACE("WCE early QueryGetData %d\\n",trackerInfo.xdndHasHDrop);
        if (trackerInfo.xdndHasHDrop)
            NtUserMessageCall(hwndTrackWindow, WINE_DRAG_DROP_SOURCE_UPDATE,
                              0, 0x180 | DROPEFFECT_COPY, NULL, NtUserDragDropCall, FALSE);
    }''')
    t=sub(t,'    DestroyWindow(hwndTrackWindow);','''    if (lab_early)
        NtUserMessageCall(hwndTrackWindow, WINE_DRAG_DROP_SOURCE_LEAVE, 0, 0, NULL, NtUserDragDropCall, FALSE);
    DestroyWindow(hwndTrackWindow);''')
    emit(path,s,t)
    path='dlls/winex11.drv/event.c'
    s=(root/('replayF'+v)/path).read_text()
    t=sub(s,'        if (attrs.map_state != IsViewable || attrs.class != InputOutput) continue;', '''        if (attrs.map_state != IsViewable) continue;
        if (attrs.class != InputOutput &&
            !(parent == root_window && attrs.class == InputOnly && attrs.override_redirect &&
              getenv("WCE_INPUT_RELAY"))) continue;''')
    t=sub(t,'            *target_out = child;', '''            if (attrs.class == InputOnly)
                TRACE_(xdnd)("WCE input relay %lx\\n",child);
            *target_out = child;''')
    t=sub(t,'    allowed &= DROPEFFECT_COPY;', '''    BOOL early = (allowed & 0x80) && getenv("WCE_EARLY_SELECTION");
    allowed &= DROPEFFECT_COPY;''')
    t=sub(t,'    POINT root_pt;','    POINT root_pt = {0};')
    a=t.index('    root_pt = virtual_screen_to_root',t.index('DWORD X11DRV_XdndSourceUpdate'))
    b=t.index('    if (!ensure_xdnd_source_window',a)
    query=t[a:b]
    query=sub(query,'        if (src->active) xdnd_source_reset( data->display, src, TRUE );','''        if (src->active && getenv("WCE_EARLY_SELECTION"))
        {
            if (src->target_win) xdnd_source_send_leave(data->display,src);
            src->target_win = src->proxy_win = None;
            src->accepted = FALSE;
            src->accepted_effect = DROPEFFECT_NONE;
        }
        else if (src->active) xdnd_source_reset( data->display, src, TRUE );''')
    t=t[:a]+'''    if (src->active && src->tracker_hwnd != tracker_hwnd) return DROPEFFECT_NONE;
    if (!early)
    {
'''+''.join('    '+l if l.strip() else l for l in query.splitlines(True))+'''    }
    else if (src->active || XGetSelectionOwner(data->display,x11drv_atom(XdndSelection)) != None)
        return DROPEFFECT_NONE;

'''+t[b:]
    t=sub(t,'    if (target != src->target_win || proxy != src->proxy_win)','''    if (early)
    {
        TRACE_(xdnd)("WCE early owner %lx\\n",src->src_win);
        return DROPEFFECT_NONE;
    }
    if (target != src->target_win || proxy != src->proxy_win)''')
    t=sub(t,'    else if (event->target == x11drv_atom(text_uri_list))','''    else if (event->target == x11drv_atom(text_uri_list) && data->xdnd_src.target_win)''')
    i=t.index('void X11DRV_XdndSourceLeave(')
    t=t[:i]+t[i:].replace('    xdnd_source_reset( data->display, &data->xdnd_src, TRUE );','    if (data->xdnd_src.tracker_hwnd == tracker_hwnd) xdnd_source_reset( data->display, &data->xdnd_src, TRUE );',1)
    emit(path,s,t)
    (out/('0011-'+v+'.patch')).write_bytes(''.join(edits).encode())
