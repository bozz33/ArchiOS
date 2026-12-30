"""Read R2.3-E laboratory artifacts. Fail on missing or unexpected outcomes."""
import hashlib, json, re, sys, zipfile
from pathlib import Path
root=Path(sys.argv[1])
def sha(b): return hashlib.sha256(b).hexdigest()
def digest(p): return sha(p.read_bytes())
def check(ok,what):
    if not ok: raise ValueError(what)
def hashes(p):
    return {Path(n).name:h for h,n in (l.split(None,1) for l in p.read_text().splitlines())}
def verify(v,variant):
    d=root/v/('test-d1-wayE-'+variant)
    mods=hashes(d/'loaded.sha')
    check(mods==hashes(root/v/'d1/sha256') and len(mods)==4,'wine')
    fox=hashes(d/'fox.sha')
    check(fox['libFOX-1.6.so.0']==digest(root/'E'/variant/'libFOX-1.6.so.0')
          and '/tmp/E/'+variant+'/libFOX-1.6.so.0' in (d/'fox.maps').read_text(),'fox')
    check('Xwayland :' in (d/'session.log').read_text(),'display')
    pe=hashes(d/'before.sha')
    check(pe['7zFM.exe']=='ebc4f14a05deb7443a2ca3c8c379b6ae1b0f1a3fe193e00f51e10da6bb3adf3a','7z')
    with zipfile.ZipFile(d/'archive/test.zip') as z:
        member=sha(z.read('alpha.txt'))
    physical=digest(d/'physical/alpha.txt')
    check(physical!=member and digest(d/'archive/test.zip')==pe['test.zip'],'fixtures')
    cases={}
    for name in ['physical-xfe-fast','physical-xfe-slow','virtual-xfe-slow','physical-xfe-key','escape-xfe']:
        f=d/'runs'/name
        rec=json.loads((f/'record.json').read_text())
        for fn,h in rec.items():
            if fn.endswith('.log'):check(digest(f/fn)==h['sha256'],fn)
        virtual=name.startswith('virtual')
        s=(f/('arc.log' if virtual else 'phys.log')).read_text(errors='replace')
        check('WCE enter' in s and any(rec['owners']) and not rec['owner_after'],name+' owner')
        check(b'IDataObject_GetData_Proxy' not in (f/'second.log').read_bytes() and 'Add to Archive' not in rec['windows'],name+' hidden')
        row=cases[name]={'record':digest(f/'record.json')}
        if name=='escape-xfe':
            check('WCE leave' in s and 'WCE drop target' not in s and rec['before']==rec['after'],name)
            row['status']='cancel'
            continue
        if virtual:
            check('physical=0' in s and 'WCE GetData request drop=0' not in s and
                  s.index('WCE drop target')<s.index('WCE request drop=1')<s.index('WCE GetData request drop=1')<s.index('XdndFinished from'),name+' order')
        click=not name.endswith('key')
        if click:
            wire=(f/'fox.log').read_text(errors='replace')
            row['events']=[l for l in wire.splitlines() if re.search(r'Event Button(Press|Release)\(|Request\(27\): UngrabPointer',l)]
            check('Event ButtonPress(' in wire and 'Event ButtonRelease(' in wire,name+' click')
            check(('UngrabPointer time=CurrentTime' in wire)==(variant=='fix'),name+' time')
        ack=re.findall(r'XdndFinished from .*?accepted=(\d)',s)
        dest='xfe/alpha.txt'
        check(dest not in rec['before'],name+' stale')
        if variant=='base' and click:
            check(ack==['0'] and rec['before']==rec['after'],name+' expected refusal')
            row['status']='refused'
        else:
            h=member if virtual else physical
            check(ack==['1'] and rec['after'].get(dest)==h==digest(d/'xfe'/(name+'.txt')),name+' copy')
            row.update(status='copy',sha256=h)
    print(v,variant,[r['status'] for r in cases.values()])
    return dict(fox=fox,wine=mods,cases=cases)
report={v:{m:verify(v,m) for m in ('base','fix')} for v in ('11','12')}
check(len({run['fox']['xfe'] for pair in report.values() for run in pair.values()})==1,'xfe')
check(len({run['fox']['libFOX-1.6.so.0'] for pair in report.values() for run in pair.values()})==2,'variants')
Path(__file__).with_name('verified.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
