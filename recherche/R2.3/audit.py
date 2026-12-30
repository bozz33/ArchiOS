"""Check actual local diffs against every touched file in two release tags."""
import concurrent.futures, hashlib, json, re, subprocess, tempfile, urllib.request
from pathlib import Path

base = Path('D:/ArchiOS')
patches = sorted((base/'r23/patches').glob('000[1234]-*.patch'))
if len(patches) != 4:
    raise ValueError(patches)
paths = sorted({f for p in patches for f in re.findall(r'^--- a/(\S+)', p.read_text(encoding='utf8'), re.M)})
report = {'patches':{p.name: hashlib.sha256(p.read_bytes()).hexdigest() for p in patches}}
for tag in ('wine-11.0', 'wine-12.0-rc3'):
    def fetch(name):
        dest = base/'r23-audit'/tag/name
        if not dest.exists():
            dest.parent.mkdir(parents=True, exist_ok=True)
            url = 'https://raw.githubusercontent.com/wine-mirror/wine/'+tag+'/'+name
            with urllib.request.urlopen(url, timeout=30) as resp:
                content = resp.read()
            dest.write_bytes(content)
        return dest.read_bytes()
    with concurrent.futures.ThreadPoolExecutor(6) as pool:
        files = dict(zip(paths, pool.map(fetch, paths)))
    results = report[tag] = {'files':{k:hashlib.sha256(v).hexdigest() for k,v in files.items()}}
    for mode in ('isolated','series'):
        results[mode] = {}
        with tempfile.TemporaryDirectory() as tmp:
            for name, content in files.items():
                target = Path(tmp)/name
                target.parent.mkdir(parents=True, exist_ok=True)
                target.write_bytes(content)
            for patch in patches:
                args = ['git','apply'] + (['--check'] if mode=='isolated' else [])
                proc = subprocess.run(args+[str(patch)],cwd=tmp,capture_output=True,text=True)
                results[mode][patch.name[:4]] = 'OK' if not proc.returncode else proc.stderr.strip()
                print(tag, mode, patch.name[:4], results[mode][patch.name[:4]])
                if proc.returncode and mode=='series':
                    break
Path('audit.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf8')
