"""Read evidence from the isolated R2.3-F displays. No Wine runtime required."""
from pathlib import Path
import sys, json, hashlib, re, zipfile
root=Path(sys.argv[1])
def check(val,why):
    if not val:raise ValueError(why)
def sha(b):return hashlib.sha256(b).hexdigest()
def digest(p):return sha(p.read_bytes())
def hashes(p):return {Path(n).name:h for h,n in (l.split(None,1) for l in p.read_text().splitlines())}
member=sha(b'archive only R2.3-C2\n')
physical=sha(b'ArchiOS R2.2\n')
incoming=sha(b'ArchiOS distinct input 23\n')
def inspect(v,m):
    d=root/v/('test-'+m)
    build=root/v/m.split('-')[0]
    edge=m.endswith('-edge')
    xds=not m.startswith('f0')
    mods=hashes(d/'loaded.sha')
    check(len(mods)==4 and mods==hashes(build/'sha256') and all(digest(build/n)==h for n,h in mods.items()),'modules')
    check('/usr/lib/x86_64-linux-gnu/libfm-gtk3' in (d/'pc.maps').read_text(),'stock libfm')
    check('/tmp/E/fix/libFOX' in (d/'fox.maps').read_text() and hashes(d/'fox.sha')['libFOX-1.6.so.0']==digest(root/'E/fix/libFOX-1.6.so.0'),'fox')
    start=hashes(d/'before.sha')
    check(start['7zFM.exe']=='ebc4f14a05deb7443a2ca3c8c379b6ae1b0f1a3fe193e00f51e10da6bb3adf3a','PE')
    check('Xwayland :' in (d/'session.log').read_text(),'display')
    check(digest(d/'physical/alpha.txt')==physical,'source')
    with zipfile.ZipFile(d/'archive/test.zip') as z:
        check(sha(z.read('alpha.txt'))==member,'member')
        if not edge:check(sha(z.read('input.txt'))==incoming,'confirm')
    text=(d/'actions').read_text(errors='replace')
    check('complete' in text,'unfinished')
    rows={}
    result=dict(modules=mods,gestures=rows,badWindowLines=text.count('BadWindow'))
    names=['virtual-pc-key','physical-pc-key','escape-pc','escape-xfe','physical-xfe-fast','physical-xfe-slow',
           'virtual-xfe-slow','physical-xfe-key','virtual-xfe-key','uri-pc-name']
    if edge:names=['escape-pc-virtual','virtual-pc-conflict','virtual-pc-recover']
    for n in names:
        f=d/'runs'/n
        virtual='virtual' in n
        r=json.loads((f/'record.json').read_text())
        for k,h in r.items():
            if k.endswith('.log'):check(digest(f/k)==h['sha256'],k)
        s=(f/('arc.log' if virtual else 'phys.log')).read_text(errors='replace')
        row=rows[n]=dict(record=digest(f/'record.json'),events=[l for l in s.splitlines() if 'WCE ' in l or 'XdndFinished from' in l])
        check(any(r['owners']) and not r['owner_after'] and 'WCE enter' in s,n+' selection')
        check(b'IDataObject_GetData_Proxy' not in (f/'second.log').read_bytes() and 'Add to Archive' not in r['windows'],n+' hidden')
        if virtual:check('physical=0' in s and 'WCE GetData request drop=0' not in s,n+' hover')
        if n.startswith('escape') or (not xds and n=='virtual-pc-key'):
            check('WCE leave' in s and 'WCE drop target' not in s and r['before']==r['after'],n)
            if virtual:check('WCE GetData' not in s,n+' extraction')
            if edge:check('XDS offer' in s,n+' offer')
            row['status']='cancel' if n.startswith('escape') else 'refusal'
            continue
        conflict=n.endswith('conflict')
        if virtual:
            check(s.index('WCE drop target')<s.index('WCE GetData request drop=1')<s.index('XdndFinished from') and s.count('WCE GetData request')==1,n+' order')
            if '-pc-' in n:
                wire=(f/'wire.log').read_text(errors='replace')
                check(s.index('XDS offer')<s.index('WCE drop target')<s.index('XDS request drop=1')<s.index('WCE GetData request')<s.index('XDS reply '+('E' if conflict else 'S')),n+' XDS')
                wire='\n'.join(l for l in wire.splitlines() if 'ClientMessage(' in l or ('XdndDirectSave0' in l and ('SelectionNotify(' in l or 'ConvertSelection' in l)))
                check(wire.index('"XdndDrop"')<wire.index('ConvertSelection')<wire.index('SelectionNotify')<wire.index('"XdndFinished"') and 'XdndDirectSave0' in wire,n+' wire')
        ack=re.findall(r'XdndFinished from .*?accepted=(\d)',s)
        if conflict:
            check(ack==['0'] and r['after']==r['before'] and digest(d/'from/existing.txt')==sha(b'do not overwrite\n'),n+' overwrite')
            row['status']='protected'
            continue
        target='xfe' if '-xfe-' in n else 'pc'
        special='Étude 東京 #% &.txt'
        path=target+'/'+(special if n=='uri-pc-name' else 'alpha.txt')
        dest=d/target/(n+'.txt')
        if target=='pc':dest=d/'from'/('recover.txt' if edge else special if n=='uri-pc-name' else n+'.txt')
        h=member if virtual else physical
        check(ack==['1'] and path not in r['before'] and r['after'].get(path)==h==digest(dest),n+' SHA')
        if n.endswith(('-slow','-fast')):
            wire=(f/'fox.log').read_text(errors='replace')
            check('Event ButtonPress(' in wire and 'Event ButtonRelease(' in wire and 'UngrabPointer time=CurrentTime' in wire,n+' mouse')
        row.update(status='copy',sha256=h)
    def follow(n):return json.loads((d/'runs'/n/'follow.json').read_text())
    if not edge:
        check(follow('archive-7z')['sha256']==member and follow('pc-physical')['sha256']==incoming,'controls')
        check(not follow('pc-cancel')['dialog'] and follow('pc-cancel')['archive']==start['test.zip'],'cancel')
        check(follow('pc-archive')['files']=={'alpha.txt':member,'input.txt':incoming},'confirm')
    else:
        s=(d/'close-target.log').read_text(errors='replace')
        check('WCE cancelled stationary' in s and 'WCE enter' in s and 'WCE GetData' not in s and 'WCE drop target' not in s,'close target')
        t=follow('double-next')
        wire=(d/'runs/double-next/wire.log').read_bytes()
        check(t['after']==[t['dialog']] and not t['remaining'] and t['sha']==start['test.zip'] and b'XdndEnter' in wire and b'XdndDrop' not in wire,'overlap')
        u=follow('source-close')
        check(u['sourceGone'] and u['closed'] and u['sha']==digest(d/'archive/test.zip')==start['test.zip'],'source')
        result['closeTarget']=digest(d/'close-target.log')
    print(v,m,[row['status'] for row in rows.values()],result['badWindowLines'])
    Path(__file__).with_name(v+'-'+m+'.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf8')
for v in ('11','12'):
    for m in sys.argv[2:] or ('f0-way-stock','f1-way-stock','f2-way-stock-edge','f2-way-stock'):inspect(v,m)
