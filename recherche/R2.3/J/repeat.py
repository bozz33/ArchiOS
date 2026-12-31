"""Optional 0016 for the laboratory only. Apply after 0015."""
import difflib
import sys
from pathlib import Path

root=Path(sys.argv[1])
for v in ("11","12"):
    p=root/f"J/{v}-ole2.c"
    old=p.read_text(encoding="utf8")
    a='  BOOL lab_early = '
    assert old.count(a)==1
    new=old.replace(a,'''  BOOL inherited_escape = GetEnvironmentVariableW(L"WCE_LAB_ESCAPE_EDGE",NULL,0) &&
                          (GetKeyState(VK_ESCAPE) & 0x8000);
'''+a)
    a="          trackerInfo.escPressed = TRUE;"
    assert new.count(a)==1
    new=new.replace(a,r'''          if (inherited_escape && (msg.lParam & (1u<<30)))
              TRACE("WCE inherited Escape repeat\n");
          else
              trackerInfo.escPressed = TRUE;''')
    a="      trackerInfo.dwKeyState = OLEDD_GetButtonState();"
    assert new.count(a)==1
    new=new.replace(a,a+'''
      if (msg.message == WM_KEYUP && msg.wParam == VK_ESCAPE) inherited_escape = FALSE;''')
    a="  TRACE(\"WCE continue hr="
    assert new.count(a)==1
    new=new.replace(a,r'''  if (trackerInfo->returnValue == DRAGDROP_S_DROP &&
      GetEnvironmentVariableW(L"WCE_LAB_ESCAPE_EDGE",NULL,0) && (GetKeyState(VK_ESCAPE) & 0x8000))
  {
      TRACE("WCE Escape held at release, cancel\n");
      trackerInfo->returnValue = DRAGDROP_S_CANCEL;
  }
'''+a)
    diff=difflib.unified_diff(old.splitlines(True),new.splitlines(True),
                              "a/dlls/ole32/ole2.c","b/dlls/ole32/ole2.c")
    Path(__file__).with_name(f"0016-{v}.patch").write_bytes("".join(diff).encode())
    p.write_bytes(new.encode())
