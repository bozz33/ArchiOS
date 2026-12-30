"""Isolated libfm experiment. Input is the pristine Debian 1.4.0-2 fm-dnd-dest.c."""
import difflib,sys
from pathlib import Path
p=Path(sys.argv[1])
s=p.read_text(encoding='utf8')
def one(t,a,b):
    if t.count(a)!=1:raise ValueError(a)
    return t.replace(a,b)
t=one(s,'    gboolean waiting_data;', '''    gboolean waiting_data;
    gboolean left;
    gboolean discard_reply;''')
a='    data = (const gchar*)gtk_selection_data_get_data_with_length'
t=one(t,a,'''    if (dd->discard_reply && info == FM_DND_DEST_TARGET_URI_LIST)
    {
        dd->discard_reply = FALSE;
        dd->waiting_data = FALSE;
        return FALSE;
    }
'''+a)
a='    /* this is XDirectSave */'
t=one(t,a,'''    /* GTK Wayland reuses the seat's destination context. Leave can also
     * precede drag-drop, so only invalidate on the next motion. */
    if (dd->left)
    {
        dd->left = FALSE;
        if (dd->context) g_clear_object(&dd->context);
        if (dd->src_files)
        {
            fm_path_list_unref(dd->src_files);
            dd->src_files = NULL;
        }
        dd->can_copy = FALSE;
        dd->src_dev = 0;
        dd->src_fs_id = NULL;
        dd->info_type = 0;
    }
    if (dd->discard_reply) return 0;

'''+a)
a='void fm_dnd_dest_drag_leave(FmDndDest* dd, GdkDragContext* drag_context, guint time)\n{\n}'
t=one(t,a,a[:-1]+'''    dd->left = TRUE;
    if (dd->waiting_data && fm_dnd_dest_find_target(dd, drag_context) ==
        dest_target_atom[FM_DND_DEST_TARGET_URI_LIST])
        dd->discard_reply = TRUE;
}''')
a=t.index('static void on_drag_leave',t.index('void fm_dnd_dest_drag_leave('))
i=t.index('{',a)+1
t=t[:i]+'\n    fm_dnd_dest_drag_leave(dd, drag_context, time);'+t[i:]
file='src/gtk/fm-dnd-dest.c'
Path(__file__).with_name('libfm-1.4.0-leave.patch').write_bytes(''.join(difflib.unified_diff(s.splitlines(True),t.splitlines(True),'a/'+file,'b/'+file)).encode())
Path(sys.argv[2]).write_bytes(t.encode())
