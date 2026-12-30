"""Generate patches on top of R2.3-C1 and Debian libfm 1.4.0-2."""
from pathlib import Path
import difflib,sys
out=Path(__file__).parent
d=Path(sys.argv[1])
def patch(name,path,src,dst):
    data=difflib.unified_diff(src.splitlines(True),dst.splitlines(True),'a/'+path,'b/'+path)
    (out/name).write_bytes(''.join(data).encode())
def before(s,a,b):
    assert s.count(a)==1,a
    return s.replace(a,b+a)
fm=(d/'fm.c').read_text()
s=before(fm,'static inline\ngboolean _on_drag_data_received(',r'''/* Experimental GTK3 receiver. A capability marker is not authentication. */
#define WCE_DEST "archios-wce-destination"
static gboolean wce_source(GdkDragContext *ctx, GdkAtom target)
{
    GdkWindow *win = gdk_drag_context_get_source_window(ctx);
    guchar *bytes = NULL;
    gint format = 0, length = 0;
    gboolean ok;
    if (!win || target != dest_target_atom[FM_DND_DEST_TARGET_URI_LIST] ||
        g_strcmp0(g_getenv("WCE_LAB_COPY"), "1")) return FALSE;
    ok = gdk_property_get(win, gdk_atom_intern_static_string("_ARCHIOS_WCE_DEFERRED_COPY"),
                          gdk_atom_intern_static_string("STRING"), 0, 4, FALSE,
                          NULL, &format, &length, &bytes) &&
         format == 8 && length == 1 && bytes && bytes[0] == '1';
    g_free(bytes);
    return ok;
}

static gboolean wce_allowed(FmFileInfo *dest, GdkDragContext *ctx)
{
    return dest && fm_file_info_is_dir(dest) &&
           fm_path_is_native(fm_file_info_get_path(dest)) &&
           (gdk_drag_context_get_actions(ctx) & GDK_ACTION_COPY);
}

typedef struct { GdkDragContext *ctx; guint time; } WceCopy;

static void wce_done(GObject *file, GAsyncResult *result, gpointer user)
{
    WceCopy *copy = user;
    gboolean ok = g_file_copy_finish(G_FILE(file), result, NULL);
    g_printerr("WCE copy completed=%d\n", ok);
    gtk_drag_finish(copy->ctx, ok, FALSE, copy->time);
    g_object_unref(copy->ctx);
    g_free(copy);
}

static void wce_receive(GdkDragContext *ctx, GtkSelectionData *sel, GFile *dir, guint time)
{
    gchar **uris = gtk_selection_data_get_uris(sel);
    gboolean started = FALSE;
    if (uris && uris[0] && !uris[1])
    {
        gchar *host = NULL, *path = g_filename_from_uri(uris[0], &host, NULL);
        if (path && (!host || !*host))
        {
            GFile *file = g_file_new_for_path(path);
            gchar *base = g_file_get_basename(file);
            if (base && *base && !strchr(base, '/') && strcmp(base, ".") && strcmp(base, "..") &&
                g_file_query_file_type(file, G_FILE_QUERY_INFO_NOFOLLOW_SYMLINKS, NULL) == G_FILE_TYPE_REGULAR)
            {
                GFile *to = g_file_get_child(dir, base);
                WceCopy *copy = g_new(WceCopy, 1);
                copy->ctx = g_object_ref(ctx);
                copy->time = time;
                g_file_copy_async(file, to, G_FILE_COPY_NOFOLLOW_SYMLINKS, G_PRIORITY_DEFAULT,
                                  NULL, NULL, NULL, wce_done, copy);
                g_object_unref(to);
                started = TRUE;
            }
            g_free(base);
            g_object_unref(file);
        }
        g_free(path);
        g_free(host);
    }
    g_strfreev(uris);
    if (!started) gtk_drag_finish(ctx, FALSE, FALSE, time);
}

''')
s=before(s,'    data = (const gchar*)gtk_selection_data_get_data_with_length', '''    GFile *dir = g_object_steal_data(G_OBJECT(drag_context), WCE_DEST);
    if (dir)
    {
        wce_receive(drag_context, sel_data, dir, time);
        g_object_unref(dir);
        return TRUE;
    }
''')
s=before(s,'        if(i == FM_DND_DEST_TARGET_XDS) /* if this is XDS */',r'''        if (wce_source(drag_context, target))
        {
            GFile *dir;
            if (!wce_allowed(dd->dest_file, drag_context)) return FALSE;
            dir = fm_path_to_gfile(fm_file_info_get_path(dd->dest_file));
            g_object_set_data_full(G_OBJECT(drag_context), WCE_DEST, dir, g_object_unref);
            g_printerr("WCE request on drop\n");
            gtk_drag_get_data(dest_widget, drag_context, target, time);
            return TRUE;
        }
''')
s=before(s,'    /* this is XDirectSave */','''    if (wce_source(drag_context, target))
        return wce_allowed(dest, drag_context) ? GDK_ACTION_COPY : 0;

''')
patch("libfm-1.4.0.patch","src/gtk/fm-dnd-dest.c",fm,s)
(d/'fm-dnd-dest.c').write_bytes(s.encode())
for v in ('11','12'):
    path='dlls/winex11.drv/event.c'
    src=(d.parent/'c1'/('edit'+v)/path).read_text()
    e=before(src,'    XChangeProperty( display, src->src_win, x11drv_atom(XdndTypeList),','''    XChangeProperty( display, src->src_win, XInternAtom( display, "_ARCHIOS_WCE_DEFERRED_COPY", False ),
                     XA_STRING, 8, PropModeReplace, (const unsigned char *)"1", 1 );
''')
    patch('0006-'+v+'.patch',path,src,e)
    (d/('event'+v+'.c')).write_bytes(e.encode())
    w=(d.parent/'c1'/('window'+v+'.c')).read_text()
    a=w.index('    ok = x11_window_matches_at_point( data->display')
    b=w.index('    if (X11DRV_check_error())',a)
    fast=w[:a]+'''    /* Ask the server for the topmost mapped child at each level. */
    {
        Window parent = root_window, child = None;
        int x, y, depth;
        ok = FALSE;
        for (depth = 0; depth < 16; ++depth)
        {
            if (!XTranslateCoordinates( data->display, root_window, parent, root_pt.x, root_pt.y,
                                        &x, &y, &child ) || !child) break;
            if (child == target_win) { ok = TRUE; break; }
            if (child == data->clip_window || child == data->selection_wnd)
            {
                ok = x11_window_matches_at_point( data->display, root_window, root_pt.x, root_pt.y,
                                                  target_win, data->clip_window, data->selection_wnd );
                break;
            }
            parent = child;
        }
    }
'''+w[b:]
    patch('0007-'+v+'.patch','dlls/winex11.drv/window.c',w,fast)
    (d/('window'+v+'.c')).write_bytes(fast.encode())
