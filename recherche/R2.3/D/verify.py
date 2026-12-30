"""Offline verification of R2.3-D. Refusals are recorded separately."""
from pathlib import Path
import json,hashlib,re,sys,statistics,zipfile,math
base=Path(sys.argv[1])
out=Path(__file__).parent
def check(ok,why):
    if not ok: raise ValueError(why)
def sha(b): return hashlib.sha256(b).hexdigest()
def digest(p): return sha(p.read_bytes())
def hashes(p):
    return {Path(n).name:h for h,n in (l.split(None,1) for l in p.read_text().splitlines())}
member=sha(b"archive only R2.3-C2\n")
physical=sha(b"ArchiOS R2.2\n")
incoming=sha(b"ArchiOS distinct input 23\n")
def inspect(v,m):
    d=base/v/('test-'+m)
    build=base/v/m.split('-')[0]
    mods=hashes(d/'loaded.sha')
    check(mods==hashes(build/'sha256') and len(mods)==4 and all(digest(build/n)==h for n,h in mods.items()),'modules')
    start=hashes(d/'before.sha')
    check(start['7zFM.exe']=='ebc4f14a05deb7443a2ca3c8c379b6ae1b0f1a3fe193e00f51e10da6bb3adf3a','PE')
    check(digest(d/'physical/alpha.txt')==physical,'source')
    with zipfile.ZipFile(d/'archive/test.zip') as z:
        check(sha(z.read('alpha.txt'))==member,'member')
        if m=='d1':check(sha(z.read('input.txt'))==incoming,'input')
    res=dict(modules=mods,pe=start['7zFM.exe'])
    if m in ('slow','fast2'):
        if m=='fast2':check(mods['winex11.so']!=hashes(base/v/'slow'/'sha256')['winex11.so'],'identical driver')
        for val in (0,1):
            times=sorted(int(n)/1e6 for n in re.findall('PROBE target='+str(val)+' ns=([0-9]+)',(d/'phys.log').read_text(errors='replace')))
            if times:res[str(val)]=dict(count=len(times),median_ms=statistics.median(times),p95_ms=times[math.ceil(.95*len(times))-1])
        check('1' in res,'missing timings')
        return res
    if m.startswith('d1-way'):
        check('/Xwayland :' in (d/'session.log').read_text() and 'kiosk-shell' in (d/'weston.log').read_text(),'Wayland')
    names=['virtual-pc-key']
    if m!='d1-stock':
        names+=['physical-pc-key','escape-pc','physical-xfe-key','virtual-xfe-key']
        names+=['escape-xfe','uri-pc-name'] if m=='d1' else ['physical-xfe-fast','physical-xfe-retry-slow','virtual-xfe-slow']
    if m=='d1-wayclock':names=names[-3:]
    for n in names:
        f=d/'runs'/n
        r=json.loads((f/'record.json').read_text())
        for k,j in r.items():
            if k.endswith('.log'):check(digest(f/k)==j['sha256'],k)
        virtual=n.startswith('virtual')
        s=(f/('arc.log' if virtual else 'phys.log')).read_text(errors='replace')
        check(any(r['owners']) and not r['owner_after'] and 'WCE enter' in s,n+' selection')
        check(b'IDataObject_GetData_Proxy' not in (f/'second.log').read_bytes() and 'Add to Archive' not in r['windows'],n+' ghost')
        if virtual:check('physical=0' in s and 'WCE GetData request drop=0' not in s,n+' hover')
        row=res[n]=dict(record=digest(f/'record.json'),events=[l for l in s.splitlines() if 'WCE ' in l or 'XdndFinished from' in l])
        if n.startswith('escape') or m=='d1-stock':
            check('WCE leave' in s and 'WCE drop target' not in s and r['before']==r['after'],n)
            if virtual:check('WCE request drop=0' in s and 'WCE GetData' not in s,'preview')
            row['status']='preview refused' if virtual else 'cancel'
            continue
        target='xfe' if '-xfe-' in n else 'pc'
        special='Étude 東京 #% &.txt'
        path=target+'/'+(special if n.startswith('uri') else 'alpha.txt')
        check(path not in r['before'],n+' stale')
        if n.endswith(('-fast','-slow')):
            fox=(f/'fox.log').read_text(errors='replace').splitlines()
            row['pointer']=[l for l in fox if any(x in l for x in ('Request(26): GrabPointer','Request(27): UngrabPointer','Event ButtonPress(','Event ButtonRelease('))]
            check(any('ButtonPress(' in l for l in row['pointer']),n+' press')
            check(any('ButtonRelease(' in l for l in row['pointer']),n+' release')
            check(any('UngrabPointer time=CurrentTime' in l for l in row['pointer'])==(m=='d1-wayclock'),n+' clock')
        ack=re.findall(r'XdndFinished from .*?accepted=(\d)',s)
        if m=='d1-way' and n.endswith(('-fast','-slow')) and ack==['0'] and path not in r['after']:
            row['status']='mouse refusal'
            continue
        h=member if virtual else physical
        check(ack==['1'] and r['after'].get(path)==h and s.count('WCE GetData request')==1,n+' copy')
        dest=d/target/(n+'.txt')
        if n.startswith('uri'):dest=d/'from'/special
        elif m=='d1' and target=='pc':dest=d/'from'/(n+'.txt')
        check(digest(dest)==h,n+' retained')
        if virtual:check(s.index('WCE drop target')<s.index('WCE request drop=1')<s.index('WCE GetData request drop=1')<s.index('XdndFinished from'),n+' order')
        row.update(status='copy',sha256=h)
    if m in ('d1','d1-way'):
        res['libfm']=[l for l in (d/'pc.log').read_text(errors='replace').splitlines() if l.startswith('WCE ')]
        check(res['libfm']==['WCE request on drop','WCE copy completed=1']*(3 if m=='d1' else 2),'libfm completion')
    if m=='d1':
        def follow(n):return json.loads((d/'runs'/n/'follow.json').read_text())
        check(follow('archive-7z')['sha256']==member and follow('pc-physical')['sha256']==incoming,'incoming')
        check(not follow('pc-cancel')['dialog'] and follow('pc-cancel')['archive']==start['test.zip'],'cancel')
        check(follow('pc-archive')['files']==dict({'alpha.txt':member,'input.txt':incoming}),'confirm')
        res['controls']=['archive-7z','pc-physical','pc-cancel','pc-archive']
    return res
for v in ('11','12'):
    for m in sys.argv[2:] or ['d1-stock','d1','d1-way','d1-wayclock','slow','fast2']:
        result=inspect(v,m)
        print(v,m,[x.get('status',x) for n,x in result.items() if n not in ('modules','pe','controls','libfm')])
        (out/(v+'-'+m+'.json')).write_text(json.dumps(result,indent=2)+'\n',encoding='utf8')
