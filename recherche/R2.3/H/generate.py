"""Generate incremental H1 on G3 (0012), without changing the driver ABI."""
import difflib
import sys
from pathlib import Path

def patch(s):
    def one(a,b):
        nonlocal s
        if s.count(a)!=1:
            raise ValueError(a)
        s=s.replace(a,b)

    a='static void xdnd_source_reset( Display *display, struct xdnd_source_state *src, BOOL send_leave )\n{'
    one(a,r'''/* Thread-affine like xdnd_src. Keep the busy latch across a nested reset
 * until the synchronous tracker callback has actually returned. */
static __thread struct
{
    unsigned long serial, current, pending;
    Atom offered;
} gesture;

static void invalidate_offer( struct xdnd_source_state *src )
{
    gesture.current = 0;
    gesture.offered = None;
    free( src->hdrop_data );
    src->hdrop_data = NULL;
    src->hdrop_size = 0;
    src->hdrop_requested = FALSE;
}

static BOOL owns_offer( Display *display, struct xdnd_source_state *src )
{
    return gesture.current && src->active && src->target_win && src->src_win && !src->selection_lost &&
           src->tracker_hwnd && XGetSelectionOwner( display, x11drv_atom(XdndSelection) ) == src->src_win;
}

static BOOL fetch_offer( Display *display, struct xdnd_source_state *src )
{
    unsigned long id = gesture.current;
    if (gesture.pending || !owns_offer( display, src )) return FALSE;
    gesture.pending = id;
    send_message( src->tracker_hwnd, xdnd_get_hdrop_msg(), 0, 0 );
    gesture.pending = 0;
    if (gesture.current != id) return FALSE;
    if (!owns_offer( display, src ))
    {
        invalidate_offer( src );
        return FALSE;
    }
    return src->hdrop_data != NULL;
}

'''+a)
    one('    src->src_win = None;\n    free( src->hdrop_data );\n    src->hdrop_data = NULL;\n    src->hdrop_size = 0;\n    src->hdrop_requested = FALSE;', '    src->src_win = None;\n    invalidate_offer( src );')
    one('    send_message(src->tracker_hwnd,xdnd_get_hdrop_msg(),0,0);','    if (!fetch_offer( d, src )) return FALSE;')
    one('    e.data.l[2] = lab_offer(display,src);',r'''    gesture.offered = lab_offer(display,src);
    if (!(gesture.current = ++gesture.serial)) gesture.current = ++gesture.serial;
    TRACE_(xdnd)("WCE generation=%lu owner=%lx target=%lx format=%lx\n",
                 gesture.current, src->src_win, src->target_win, gesture.offered);
    e.data.l[2] = gesture.offered;''')
    one('if (!data || !data->xdnd_src.active || event->owner != data->xdnd_src.src_win)', '''if (!data || gesture.pending || event->selection != x11drv_atom(XdndSelection) ||
        event->owner != data->xdnd_src.src_win || !data->xdnd_src.active || !event->owner ||
        XGetSelectionOwner( display, event->selection ) != event->owner ||
        (event->target != x11drv_atom(TARGETS) && (!gesture.current || event->target != gesture.offered)))''')
    one('Atom targets[2] = { x11drv_atom(TARGETS), x11drv_atom(text_uri_list) };','Atom targets[2] = { x11drv_atom(TARGETS), gesture.offered ? gesture.offered : x11drv_atom(text_uri_list) };')
    one('            send_message( src->tracker_hwnd, xdnd_get_hdrop_msg(), 0, 0 );','''            if (!fetch_offer( display, src ))
            {
                rprop = None;
                goto reply;
            }''')
    one('if (!data || !data->xdnd_src.active || !buf || size', '''if (!data || !gesture.pending || gesture.pending != gesture.current ||
        !owns_offer( data->display, &data->xdnd_src ) || !buf || size''')
    one('                src->target_win = src->proxy_win = None;', '                invalidate_offer( src );\n                src->target_win = src->proxy_win = None;')
    i=s.index('        if (getenv("WCE_INPUT_RELAY"))\n        {\n            /* Never carry')
    j=s.index('        src->target_win = target;',i)
    return s[:i]+'        invalidate_offer( src );\n'+s[j:]

root=Path(sys.argv[1])
(root/'H').mkdir(exist_ok=True)
for v in ('11','12'):
    old=(root/f'G/safe{v}-event.c').read_text(encoding='utf8')
    new=patch(old)
    (root/f'H/{v}-event.c').write_bytes(new.encode())
    file='dlls/winex11.drv/event.c'
    diff=difflib.unified_diff(old.splitlines(True),new.splitlines(True),'a/'+file,'b/'+file)
    Path(__file__).with_name(f'0013-{v}.patch').write_bytes(''.join(diff).encode())
