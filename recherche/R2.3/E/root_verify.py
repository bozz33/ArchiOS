import json,hashlib,sys
from pathlib import Path
root=Path(sys.argv[1])
d=root/'E'/'rootE'
def require(x,reason):
    if not x:raise ValueError(reason)
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def hashes(p):return {Path(n).name:h for h,n in (l.split(None,1) for l in p.read_text().splitlines())}
require(' -rootless ' in (d/'xwayland.txt').read_text(),'display')
require('complete' in (d/'series.log').read_text(),'incomplete')
result={}
for v in ['11','12']:
    for mode in ['base','fix']:
        folder=d/(v+'-'+mode)
        mods=hashes(root/v/'d1/sha256')
        if mode=='fix':mods['ole32.dll']=digest(root/'E/ole'/(v+'.dll'))
        require(hashes(folder/'maps.sha')==mods,'modules')
        log=(folder/'source.log').read_text(errors='replace')
        require(log.count(':DoDragDrop ')==1 and 'physical=1' in log,'gesture')
        require('pcmanfm' in (folder/'windows').read_text(),'pc')
        dest=folder/'alpha.txt'
        row=result[folder.name]=dict(modules=mods,trace=digest(folder/'source.log'),events=[l for l in log.splitlines() if 'WCE ' in l or 'XdndFinished from' in l])
        if mode=='base':
            require('WCE enter' not in log and not dest.exists(),'control')
        else:
            require(log.index('WCE enter')<log.index('WCE drop target')<log.index('XdndFinished from') and 'accepted=1 effect=0x1' in log,'transfer')
            require(digest(dest)==digest(d/'physical/alpha.txt')==hashlib.sha256(b'ArchiOS R2.2\n').hexdigest(),'content')
            row['sha256']=digest(dest)
        print(folder.name,'copy' if dest.exists() else 'no XDND enter')
Path(__file__).with_name('root_verified.json').write_text(json.dumps(result,indent=2)+'\n',encoding='utf8')
