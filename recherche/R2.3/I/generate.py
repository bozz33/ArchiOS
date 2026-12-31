"""Produce 0014 against H2, restricted to the 7zFM laboratory."""
from pathlib import Path
import difflib
import sys


def one(s, key, replacement):
    if s.count(key) != 1:
        raise ValueError(key)
    return s.replace(key, replacement)


def ole(s):
    s = one(s, 'GetEnvironmentVariableW(L"WCE_LAB_XDS_DIR",NULL,0)) lab_drag_title(title);',
            '''(GetEnvironmentVariableW(L"WCE_LAB_XDS_DIR",NULL,0) ||
             GetEnvironmentVariableW(L"WCE_LAB_STAGE",NULL,0))) lab_drag_title(title);''')
    s = one(s, 'lab_early && trackerInfo.physicalPreview &&',
            '''lab_early && (trackerInfo.physicalPreview ||
        (GetEnvironmentVariableW(L"WCE_LAB_STAGE",NULL,0) && !wcsncmp(lab_title,L"WCE:",4))) &&''')
    return s


def event(s):
    s = one(s,'    Atom offered;', '''    Atom offered;
    char dir[64], name[256];''')
    s = one(s,'    gesture.current = 0;', '''    /* Only empty offers are removed here. A receiver may still be reading
     * a published copy after Finished. The lab reaps it after verification. */
    if (gesture.dir[0]) rmdir(gesture.dir);
    gesture.dir[0] = gesture.name[0] = 0;
    gesture.current = 0;''')
    a='        if (!src->hdrop_data && (!src->hdrop_requested || src->awaiting_finished) && src->tracker_hwnd)'
    s = one(s,a,r'''        if (getenv("WCE_LAB_STAGE") && lab_name(src,gesture.name))
        {
            char uri[384];
            if (!gesture.dir[0])
            {
                strcpy(gesture.dir,"/tmp/wce-zip-XXXXXX");
                if (!mkdtemp(gesture.dir))
                {
                    gesture.dir[0]=0;
                    rprop=None;
                    goto reply;
                }
            }
            snprintf(uri,sizeof(uri),"file://%s/%s\r\n",gesture.dir,gesture.name);
            TRACE_(xdnd)("WCE staged URI generation=%lu dir=%s\n",gesture.current,gesture.dir);
            XChangeProperty(display,event->requestor,rprop,event->target,8,PropModeReplace,
                            (unsigned char *)uri,strlen(uri));
            src->hdrop_requested=TRUE;
            goto reply;
        }
'''+a)
    a='    if (getenv("WCE_INPUT_RELAY"))\n    {\n        XWindowAttributes attrs;'
    return one(s,a,r'''    /* OLE has returned DRAGDROP_S_DROP. Never query CF_HDROP for a
     * virtual item while hovering, nor without a fresh preview. */
    if (gesture.dir[0])
    {
        unsigned long generation = gesture.current;
        TRACE_(xdnd)("WCE release generation=%lu\n",generation);
        if (!src->hdrop_requested || !fetch_offer(data->display,src) ||
            !lab_copy(src,gesture.dir,gesture.name))
        {
            if (gesture.current == generation) xdnd_source_reset(data->display,src,TRUE);
            return DROPEFFECT_NONE;
        }
        TRACE_(xdnd)("WCE staged ready generation=%lu\n",generation);
    }

'''+a)


root=Path(sys.argv[1])
(root/'I').mkdir(exist_ok=True)
for v in ('11','12'):
    diff=[]
    for path, transform, file in [(f'G/safe{v}-ole2.c',ole,'ole32/ole2.c'),
                                  (f'H/{v}-event.c',event,'winex11.drv/event.c')]:
        old=(root/path).read_text(encoding='utf8')
        new=transform(old)
        (root/f'I/{v}-{Path(file).name}').write_bytes(new.encode())
        diff.extend(difflib.unified_diff(old.splitlines(True),new.splitlines(True),
                    'a/dlls/'+file,'b/dlls/'+file))
    Path(__file__).with_name(f'0014-{v}.patch').write_bytes(''.join(diff).encode())
