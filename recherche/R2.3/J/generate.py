"""J1 adds the diagnostic probes and a private, supervised root to I1."""
import difflib
from pathlib import Path
import sys
import probe  # writes the instrumented sources

root=Path(sys.argv[1])
for v in ("11","12"):
    path=root/f"J/{v}-event.c"
    old=path.read_text(encoding="utf8")
    a='                strcpy(gesture.dir,"/tmp/wce-zip-XXXXXX");'
    assert old.count(a)==1
    new=old.replace(a,'''                const char *root = getenv("WCE_LAB_ROOT");
                struct stat st;
                if (!root || strncmp(root,"/tmp/wce-j-",11) || strlen(root)!=19 ||
                    strspn(root+11,"abcdefghijklmnopqrstuvwxyz0123456789_")!=8 ||
                    lstat(root,&st) || !S_ISDIR(st.st_mode) || st.st_uid!=geteuid() ||
                    (st.st_mode & 0777)!=0700)
                {
                    rprop=None;
                    goto reply;
                }
                snprintf(gesture.dir,sizeof(gesture.dir),"%s/wce-zip-XXXXXX",root);''')
    a='        if (getenv("WCE_LAB_STAGE") && lab_name(src,gesture.name))'
    assert old.count(a)==1
    new=new.replace(a,'''        /* Bind the first advertised name to this offer for repeated requests. */
        if (gesture.dir[0] || (getenv("WCE_LAB_STAGE") && lab_name(src,gesture.name)))''')
    path.write_bytes(new.encode())
    ole=root/f"J/{v}-ole2.c"
    s=ole.read_text(encoding="utf8")
    a="trackerInfo.escPressed = TRUE;"
    assert s.count(a)==1
    s=s.replace(a,r'''TRACE("WCE Escape previous=%d time=%lu\n",!!(msg.lParam & (1u<<30)),msg.time);
          trackerInfo.escPressed = TRUE;''')
    ole.write_bytes(s.encode())
    diff=[]
    for file in ("ole32/ole2.c","winex11.drv/event.c"):
        name=f"{v}-{Path(file).name}"
        diff.extend(difflib.unified_diff((root/"I"/name).read_text(encoding="utf8").splitlines(True),
                    (root/"J"/name).read_text(encoding="utf8").splitlines(True),
                    "a/dlls/"+file,"b/dlls/"+file))
    Path(__file__).with_name(f"0015-{v}.patch").write_bytes("".join(diff).encode())
