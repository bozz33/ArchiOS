"""Replay the recorded H campaign. Negative controls are explicitly expected."""
import hashlib
import json
import re
import sys
import zipfile
from pathlib import Path


def check(condition, label):
    if not condition:
        raise ValueError(str(label))


def read(path):
    return path.read_text(encoding='utf8', errors='replace')


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def manifest(path):
    return {Path(name).name: value for value, name in
            (line.split(None, 1) for line in read(path).splitlines())}


def received(path):
    return {file.name: digest(file) for file in path.glob('*.txt')}


def verify(root):
    lab = root/'H/mutterH'
    expected = {name: hashlib.sha256(data).hexdigest() for name, data in
                [('alpha.txt', b'ArchiOS R2.2\n'), ('beta.txt', b'Second file after cancel\n')]}
    for folder in ('pair', 'physical'):
        check(received(lab/folder) == expected, folder)
    with zipfile.ZipFile(lab/'archive/test.zip') as archive:
        check(archive.read('alpha.txt') == b'archive only R2.3-C2\n', 'archive')
    report = {'fixtures': expected, 'controls': {}, 'wine': {}}
    for mode, name, requests in [('base', 'alpha.txt', 1), ('fixed', 'beta.txt', 2)]:
        path = lab/mode
        log = read(path/'pc.log')
        check('/tmp/hfm/'+mode+'/' in read(path/'maps'), mode)
        check(not read(path/'cancel.files') and read(path/'beta.files').splitlines() == [name], mode)
        check(received(path) == {name: expected[name]}, mode)
        check(len(re.findall(r'wl_data_device#\d+\.enter\(', log)) == 2 and
              len(re.findall(r'wl_data_device#\d+\.drop\(', log)) == 1 and
              log.count('.receive("text/uri-list"') == requests, mode)
        report['controls'][mode] = dict(file=name, requests=requests, log=digest(path/'pc.log'),
            library=digest(root/'H/hfm'/mode/'libfm-gtk3.so.4'))

    for v in ('11', '12'):
        for lib, version, kind in [('fixed','h2','pair'), ('stock','h2','pair'),
                                   ('fixed','g3','pair'), ('fixed','h2','zip')]:
            spec = '-'.join((lib, version, v, kind))
            folder = lab/spec
            prefix = '/tmp/hfm/fixed/' if lib == 'fixed' else '/usr/lib/x86_64-linux-gnu/'
            check(prefix+'libfm-gtk3' in read(folder/'maps') and
                  read(folder/'end').strip() == 'alive', spec)
            data = folder/'data'
            build = root/v/version
            modules = manifest(build/'sha256')
            check(len(modules) == 4 and manifest(data/'maps.sha') == modules and
                  all(digest(build/n) == h for n,h in modules.items()), spec)
            cases = {}
            report['wine'][spec] = dict(modules=modules, cases=cases)
            actions = ['cancel','beta-after']
            if kind == 'zip':
                actions = ['copy']
            elif lib == 'fixed' and version == 'h2':
                actions += ['copy','beta-first','repeat-cancel','beta-repeat']
            owners = set()
            for index, action in enumerate(actions, 1):
                p = data/action
                s = read(p/'wine.log')
                way = read(p/'wayland.log')
                check(read(p/'owner').strip() == '0' and
                      len(re.findall(r':DoDragDrop [0-9A-Fa-f]{8}',s)) == 1, p)
                files = received(p)
                drop = bool(re.search(r'wl_data_device#\d+\.drop\(',way))
                requests = way.count('.receive("text/uri-list"')
                row = cases[action] = dict(files=files, requests=requests, owner_after_1s=0,
                    wine=digest(p/'wine.log'), wayland=digest(p/'wayland.log'))
                if kind == 'zip':
                    check('physical=0' in s and 'WCE GetData request' not in s and
                          'WCE early owner' not in s and not files and not drop, p)
                    row['result'] = 'unsupported'
                    continue
                check('WCE input relay' in s and re.search(r'wl_data_device#\d+\.enter\(',way), p)
                if version == 'h2':
                    ids = re.findall(r'WCE generation=(\d+) owner=(\w+) target=(\w+) format=(\w+)',s)
                    check(len(ids) == 1 and int(ids[0][0]) == index and ids[0][1] not in owners, p)
                    owners.add(ids[0][1])
                    row['generation'] = index
                if action.endswith('cancel') or lib == 'stock':
                    check(not files and not drop and 'WCE leave' in s and 'WCE drop target' not in s, p)
                    if action.endswith('cancel'):
                        check(requests == 1 and 'WCE GetData request' in s, p)
                        row['result'] = 'cancel'
                    else:
                        check(not requests and 'WCE blocked relay drop' in s and 'WCE GetData request' not in s, p)
                        row['result'] = 'blocked'
                else:
                    name = 'alpha.txt' if action == 'copy' else 'beta.txt'
                    check(files == {name: expected[name]} and requests == 1 and drop and '.finish()' in way, p)
                    check(s.index('WCE enter') < s.index('WCE GetData request') <
                          s.index('WCE drop target') < s.index('XdndFinished from') and
                          'accepted=1 effect=0x1' in s.split('XdndFinished from')[-1], p)
                    row['result'] = 'copy'
            print(spec, [c['result'] for c in cases.values()])
    return report


if __name__ == '__main__':
    result = verify(Path(sys.argv[1]))
    Path(__file__).with_name('verified.json').write_bytes((json.dumps(result, indent=2)+'\n').encode())
