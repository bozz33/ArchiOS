/* 7zFM laboratory adapter only. Never ask for CF_HDROP here. */
static void lab_drag_title(WCHAR *title)
{
    HWND list=GetFocus();
    WCHAR cls[64];
    LVITEMW item={0};
    int index, count;
    if (!list || GetWindowThreadProcessId(list,NULL)!=GetCurrentThreadId() ||
        !GetClassNameW(list,cls,ARRAY_SIZE(cls))) return;
    TRACE("WCE focus %s\n",debugstr_w(cls));
    if (lstrcmpiW(cls,L"SysListView32") || SendMessageW(list,LVM_GETSELECTEDCOUNT,0,0)!=1) return;
    index=SendMessageW(list,LVM_GETNEXTITEM,-1,LVNI_SELECTED);
    if (index<0) return;
    item.pszText=title+4;
    item.cchTextMax=256;
    count=SendMessageW(list,LVM_GETITEMTEXTW,index,(LPARAM)&item);
    if (count<=0 || count>240) return;
    memcpy(title,L"WCE:",4*sizeof(WCHAR));
    TRACE("WCE selected %s\n",debugstr_w(title));
}
