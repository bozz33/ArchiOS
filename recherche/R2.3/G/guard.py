"""Guard physical previews relayed to a native Wayland client, on top of 0011."""
import sys,difflib
from pathlib import Path
root=Path(sys.argv[1])
for v in ['11','12']:
    diff=[]
    for path in ['dlls/ole32/ole2.c','dlls/winex11.drv/event.c']:
        file=root/(v+'-'+Path(path).name)
        s=file.read_text()
        if file.name.endswith('ole2.c'):
            t=s.replace('if (lab_early && (dwOKEffect & DROPEFFECT_COPY))','if (lab_early && trackerInfo.physicalPreview && (dwOKEffect & DROPEFFECT_COPY))')
        else:
            t=s.replace('''        src->target_win = target;
        src->proxy_win = proxy;''','''        if (getenv("WCE_INPUT_RELAY"))
        {
            /* Never carry a file list from one recipient to another. */
            free(src->hdrop_data);
            src->hdrop_data = NULL;
            src->hdrop_size = 0;
            src->hdrop_requested = FALSE;
        }
        src->target_win = target;
        src->proxy_win = proxy;''')
            a='    TRACE_(xdnd)( "WCE drop target='
            assert s.count(a)==1
            t=t.replace(a,'''    if (getenv("WCE_INPUT_RELAY"))
    {
        XWindowAttributes attrs;
        Status found;
        X11DRV_expect_error(data->display, is_bad_window_error, NULL);
        found = XGetWindowAttributes(data->display, src->target_win, &attrs);
        if (X11DRV_check_error() || !found || attrs.map_state != IsViewable ||
            (attrs.class == InputOnly && (!src->hdrop_requested || !src->hdrop_data)))
        {
            TRACE_(xdnd)("WCE blocked relay drop without visible target and current preview\\n");
            xdnd_source_reset(data->display, src, TRUE);
            return DROPEFFECT_NONE;
        }
    }

'''+a)
        assert t!=s
        diff.extend(difflib.unified_diff(s.splitlines(True),t.splitlines(True),'a/'+path,'b/'+path))
        file.with_name('safe'+file.name).write_bytes(t.encode())
    Path(__file__).with_name('0012-'+v+'.patch').write_bytes(''.join(diff).encode())
