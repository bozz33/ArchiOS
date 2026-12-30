"""Validate the recorded Weston controls and Mutter matrix, independently of the live displays."""
import hashlib, json, re, sys, zipfile
from pathlib import Path
root=Path(sys.argv[1])
w=root/'G/westG'
g=root/'G/mutterG'
def check(ok,name):
    if not ok: raise ValueError(name)
def sha(b):return hashlib.sha256(b).hexdigest()
def digest(p):return sha(p.read_bytes())
def read(p):return p.read_text(errors='replace')
def hashes(p):return {Path(n).name:h for h,n in (l.split(None,1) for l in read(p).splitlines())}
def wl(log,method):
    return bool(re.search(r'wl_data_device#\d+\.'+method+r'\(',log))
physical=sha(b'ArchiOS R2.2\n')
check(hashes(w/'physical.sha')['alpha.txt']==physical and not read(w/'received'),'Weston X11 source')
check('SetSelectionOwner' in read(w/'wire-first.log') and 'XdndSelection owner:' in read(w/'server-first.log'),'X11 drag')
check(not wl(read(w/'pc-first.log'),'enter') and not wl(read(w/'pc-first.log'),'drop'),'Weston negative')
check('xdg_toplevel' in read(w/'pc.log') and 'dnd_finished()' in read(w/'srcwl.log') and wl(read(w/'pc.log'),'drop') and digest(w/'pc/alpha.txt')==physical and not (w/'physical/alpha.txt').exists(),'Weston native move')
check(digest(g/'physical/alpha.txt')==digest(g/'control.txt')==physical,'Mutter X11 control')
check('xdg_toplevel' in read(g/'pc.log') and 'wl_data_device_manager' in read(g/'pc.log'),'native')
check(' -rootless ' in read(g/'xwayland.txt'),'rootless')
check('DoDragDrop' in read(g/'11-f2/phys.log') and 'WCE enter' not in read(g/'11-f2/phys.log'),'F2')
with zipfile.ZipFile(g/'archive/test.zip') as z:
    check(z.read('alpha.txt')==b'archive only R2.3-C2\n','zip fixture')
report={'controls':{'Weston X11':'no offer','Weston Wayland':'move','Mutter X11':'copy','Mutter Wine 11 F2':'no enter'}}
for v in ('11','12'):
    build=root/v/'g2'
    mods=hashes(build/'sha256')
    check(len(mods)==4 and all(digest(build/n)==h for n,h in mods.items()),'binaries')
    rows={}
    report[v]={'modules':mods,'cases':rows}
    for mode in ['base','relay','early','both','zip']:
        d=g/(v+'-g2-'+mode)
        check(hashes(d/'maps.sha')==mods,str(d))
        for op in (['copy','cancel','recover'] if mode=='both' else ['copy']):
            p=d/op
            name=mode+'/'+op
            s=read(p/'wine.log')
            way=read(p/'wayland.log')
            row=rows[name]={'wine':digest(p/'wine.log'),'wayland':digest(p/'wayland.log'),'hover':digest(p/'hover')}
            row['owner_after_1s']=int(read(p/'owner'))
            check(len(re.findall(r':DoDragDrop [0-9A-Fa-f]{8}',s))==1 and bool(row['owner_after_1s'])==(mode in ('early','zip')),name+' owner')
            check(hashes(p/'source.sha')['alpha.txt']==physical,'source')
            if mode=='zip' and v=='12':
                check('WCE enter' not in s and 'WCE GetData' not in s,'lost receiver')
                row['result']='receiver absent - excluded'
                continue
            early=mode in ('early','both','zip')
            check(('WCE early owner' in s)==early,name+' selection')
            check(('470x587+35+117' in read(p/'hover'))==early,name+' proxy')
            success=mode=='both' and op!='cancel'
            check((p/'alpha.txt').exists()==success,name+' output')
            if mode in ('base','relay','early'):
                check('WCE enter' not in s and not wl(way,'drop'),name)
                row['result']='no XDND enter'
            else:
                check('WCE input relay' in s and 'WCE enter' in s and wl(way,'enter'),name+' enter')
                if op=='recover':
                    check('WCE GetData request' not in s and '.receive(' not in way and digest(p/'alpha.txt')==physical, name)
                    row['result']='ambiguous cached URI - excluded'
                    continue
                check('.receive("text/uri-list"' in way,name+' uri')
                if success:
                    check(wl(way,'drop') and '.finish()' in way and 'accepted=1 effect=0x1' in s.split('XdndFinished from')[-1] and 'XdndFinished from' in s,name+' ack')
                    check(digest(p/'alpha.txt')==physical,name+' hash')
                    row.update(result='copy',sha256=physical)
                else:
                    check('WCE drop target' not in s and 'WCE leave' in s and not wl(way,'drop'),name+' leave')
                    if mode=='zip':
                        check('physical=0' in s and 'WCE GetData request' not in s,name+' extraction')
                    row['result']='cancel' if op=='cancel' else 'virtual refused'
            print(v,name,row['result'])

beta=sha(b'Second file after cancel\n')
check(digest(g/'pair/beta.txt')==beta and digest(g/'pair/alpha.txt')==physical,'pair')
d=g/'11-g2-pair'
check(digest(d/'beta/alpha.txt')==physical and not (d/'beta/beta.txt').exists(),'stale')
check('WCE GetData request' not in read(d/'beta/wine.log') and wl(read(d/'beta/wayland.log'),'drop'),'unexpected reuse')
check(digest(d/'beta-alone/beta.txt')==beta,'independent beta')
report['11']['stale_before_guard']='alpha received instead of beta'
for v in ('11','12'):
    build=root/v/'g3'
    mods=hashes(build/'sha256')
    check(len(mods)==4 and all(digest(build/n)==h for n,h in mods.items()),'guard modules')
    rows={}
    report[v]['guard']={'modules':mods,'cases':rows}
    for kind,op in [('zip','copy'),('pair','copy'),('pair','beta-first'),('pair','cancel'),('pair','beta-after')]:
        d=g/(v+'-g3-'+kind)
        check(hashes(d/'maps.sha')==mods,str(d))
        p=d/op
        s=read(p/'wine.log')
        way=read(p/'wayland.log')
        name=kind+'/'+op
        check(len(re.findall(r':DoDragDrop [0-9A-Fa-f]{8}',s))==1 and read(p/'owner').strip()=='0',name+' owner')
        row=rows[name]={'wine':digest(p/'wine.log'),'wayland':digest(p/'wayland.log')}
        files={f.name:digest(f) for f in p.glob('*.txt')}
        if kind=='zip':
            check('physical=0' in s and 'WCE GetData request' not in s and 'WCE early owner' not in s and not files and not wl(way,'drop'),name)
            row['result']='unsupported, not extracted'
        elif op in ('cancel','beta-after'):
            check('WCE leave' in s and not files and not wl(way,'drop') and 'WCE drop target' not in s,name)
            if op=='beta-after':
                check('WCE blocked relay drop' in s and 'WCE GetData request' not in s and '.receive(' not in way,name+' stale')
            row['result']='cancel' if op=='cancel' else 'blocked'
        else:
            expected={'alpha.txt':physical} if op=='copy' else {'beta.txt':beta}
            check(files==expected,name+' hash')
            check(wl(way,'enter') and wl(way,'drop') and '.receive("text/uri-list"' in way and '.finish()' in way,name+' Wayland')
            check('WCE input relay' in s and s.index('WCE early owner')<s.index('WCE enter')<s.index('WCE GetData request')<s.index('WCE drop target')<s.index('XdndFinished from') and 'accepted=1 effect=0x1' in s.split('XdndFinished from')[-1],name+' sequence')
            row.update(result='copy',files=files)
        print(v,name,row['result'])
Path(__file__).with_name('verified.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
