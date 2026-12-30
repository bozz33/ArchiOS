"""Measure runs and retain failures without treating them as successes."""
from pathlib import Path
import sys,json,re,statistics,math,hashlib
root=Path(sys.argv[1])
def check(ok,label):
    if not ok:raise ValueError(label)
def hashes(p):
    return {Path(n).name:h for h,n in (l.split(None,1) for l in p.read_text().splitlines())}
d=root/'F/nativeF'
check(hashes(d/'loaded.sha')==hashes(root/'11/f1/sha256'),'f1 native')
s=(d/'phys.log').read_text(errors='replace')
pc=(d/'pc.log').read_text(errors='replace')
check('xdg_toplevel' in pc and 'wl_data_device_manager' in pc and ' -rootless' in (d/'xwayland.txt').read_text(),'wayland')
check(s.count(':DoDragDrop ')==s.count('WCE QueryGetData 1')==2 and 'WCE enter' not in s,'native failure classification')
check(not (d/'received').read_text().strip() and not re.search(r'wl_data_device#\d+\.(enter|drop)\(',pc),'native received')
check('IsUnMapped' in (d/'proxy').read_text(),'proxy')
result={'native':dict(attempts=2,received=0,proxy=(d/'proxy').read_text(),traces={p:hashlib.sha256((d/p).read_bytes()).hexdigest() for p in ['pc.log','phys.log','loaded.sha','weston.log']})}
for v in ('11','12'):
    old=root/v/'test-f1-way-stock-edge'
    new=root/v/'test-f2-way-stock-edge'
    count=lambda folder:(folder/'second.log').read_bytes().count(b'IDataObject_GetData_Proxy')
    check(count(old)>0 and count(new)==0,'unexpected OLE call count')
    d=root/v/'test-fprobe-stock'
    mods=hashes(d/'loaded.sha')
    check(mods==hashes(root/v/'fprobe/sha256') and mods['ole32.dll']==hashes(root/v/'f2/sha256')['ole32.dll'],'probe')
    stats=[]
    alltimes=[]
    for i in (1,2,3):
        times=[int(n)/1e6 for n in re.findall('PROBE target=1 ns=([0-9]+)',(d/f'sweep{i}.log').read_text())]
        check(len(times)>30,'sample')
        alltimes+=times
        stats.append(dict(n=len(times),median_ms=statistics.median(times)))
    row=result[v]=dict(unexpected_calls_before=count(old),unexpected_calls_after=count(new),sweeps=stats,
        total=len(alltimes),median_ms=statistics.median(alltimes),p95_ms=sorted(alltimes)[math.ceil(len(alltimes)*.95)-1])
    print(v,row)
Path(__file__).with_name('measurements.json').write_text(json.dumps(result,indent=2)+'\n')
