/* Isolated XDS experiment. Accept only the private lab directory, never an
 * arbitrary destination supplied by the X client. Single ASCII basename. */
static BOOL lab_name( struct xdnd_source_state *src, char *name )
{
    WCHAR title[280];
    int i, n = NtUserInternalGetWindowText( src->tracker_hwnd, title, ARRAY_SIZE(title) );
    if (n <= 4 || n > 244 || title[0]!='W' || title[1]!='C' || title[2]!='E' || title[3]!=':') return FALSE;
    for (i=4; i<n; i++)
    {
        WCHAR c=title[i];
        if (!((c>='a' && c<='z') || (c>='A' && c<='Z') || (c>='0' && c<='9') ||
              c=='_' || c=='-' || (c=='.' && i>4))) return FALSE;
        name[i-4]=c;
    }
    name[n-4]=0;
    return TRUE;
}

static Atom lab_offer( Display *d, struct xdnd_source_state *src )
{
    XClassHint cls={0};
    char name[256];
    BOOL pc;
    Atom atom;
    if (!getenv("WCE_LAB_XDS_DIR") || !lab_name(src,name)) return x11drv_atom(text_uri_list);
    X11DRV_expect_error(d,is_bad_window_error,NULL);
    pc = XGetClassHint(d,src->target_win,&cls) && cls.res_class && !strcmp(cls.res_class,"Pcmanfm");
    if (cls.res_name) XFree(cls.res_name);
    if (cls.res_class) XFree(cls.res_class);
    if (X11DRV_check_error() || !pc) return x11drv_atom(text_uri_list);
    atom=XInternAtom(d,"XdndDirectSave0",False);
    XChangeProperty(d,src->src_win,atom,XInternAtom(d,"text/plain",False),8,PropModeReplace,
                    (const unsigned char *)name,strlen(name));
    TRACE_(xdnd)("WCE XDS offer %s\n",name);
    return atom;
}

static BOOL lab_copy( struct xdnd_source_state *src, const char *dir, const char *name )
{
    const DROPFILES *drop=src->hdrop_data;
    const WCHAR *dos;
    char *path=NULL, tmp[768], dst[768], buf[8192];
    int in=-1,out=-1;
    struct stat st;
    ssize_t n;
    BOOL ok=FALSE;
    if (!drop || !drop->fWide) return FALSE;
    dos=(const WCHAR *)((const char *)drop+drop->pFiles);
    while (*dos) dos++;
    if (dos[1]) return FALSE;
    dos=(const WCHAR *)((const char *)drop+drop->pFiles);
    if (ntdll_get_unix_file_name(dos,&path,FILE_OPEN)) return FALSE;
    if (!strrchr(path,'/') || strcmp(strrchr(path,'/')+1,name)) goto done;
    in=open(path,O_RDONLY|O_NOFOLLOW|O_NONBLOCK);
    if (in<0 || fstat(in,&st) || !S_ISREG(st.st_mode) || st.st_size>16*1024*1024) goto done;
    snprintf(tmp,sizeof(tmp),"%s/.wce-XXXXXX",dir);
    snprintf(dst,sizeof(dst),"%s/%s",dir,name);
    out=mkstemp(tmp);
    if (out<0) goto done;
    while ((n=read(in,buf,sizeof(buf)))>0) if (write(out,buf,n)!=n) goto done;
    if (!n && lseek(out,0,SEEK_CUR)==st.st_size && !fsync(out)) ok=!link(tmp,dst);
done:
    if (out>=0) { close(out); unlink(tmp); }
    if (in>=0) close(in);
    free(path);
    return ok;
}

static BOOL lab_save( Display *d, struct xdnd_source_state *src, Atom atom )
{
    const char *dir=getenv("WCE_LAB_XDS_DIR");
    char expected[768],name[256];
    Atom type, plain=XInternAtom(d,"text/plain",False);
    unsigned long count,rest;
    int format;
    unsigned char *bytes=NULL;
    BOOL valid;
    if (!src->awaiting_finished || src->hdrop_requested || !dir || strlen(dir)>400 ||
        strncmp(dir,"/tmp/wce23/",11) || !lab_name(src,name)) return FALSE;
    snprintf(expected,sizeof(expected),"file://%s/%s",dir,name);
    valid=XGetWindowProperty(d,src->src_win,atom,0,256,False,plain,&type,&format,&count,&rest,&bytes)==Success &&
          type==plain && format==8 && !rest && count==strlen(expected) && bytes && !memcmp(bytes,expected,count);
    if (bytes) XFree(bytes);
    if (!valid) return FALSE;
    src->hdrop_requested=TRUE;
    TRACE_(xdnd)("WCE XDS request drop=1\n");
    send_message(src->tracker_hwnd,xdnd_get_hdrop_msg(),0,0);
    return lab_copy(src,dir,name);
}
