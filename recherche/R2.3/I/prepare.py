"""Adapt the H isolated bench to Mutter on the given XWayland display."""
from pathlib import Path
import sys
here=Path(__file__).resolve().parent
for name in ('safe','pair','zip','pair-drag','matrix'):
    s=(here.parent/'H'/f'{name}.sh').read_text(encoding='utf8')
    s=s.replace('mutterH','mutterI').replace('DISPLAY=:0 ',f'DISPLAY=:{int(sys.argv[1])} ')
    s=s.replace('/tmp/h','/tmp/i').replace('/tmp/ifm','/tmp/hfm')
    s=s.replace('fixed-h2-*','fixed-i*-*')
    if name=='safe':
        s=s.replace('v=$1','v=$1\nexport WCE_LAB_STAGE=1')
        s=s.replace('    bash /tmp/ipair-drag.sh "$v-$3-zip/copy" "$2"', '''    if [[ $2 == fixed-* ]];then
      bash /tmp/ipair-drag.sh "$v-$3-zip/cancel" "$2"
      sleep 1.5
    fi
    bash /tmp/ipair-drag.sh "$v-$3-zip/copy" "$2"''')
    if name=='pair-drag':
        s=s.replace('if [[ $1 == *cancel ]]', '''find /tmp -maxdepth 2 -path '/tmp/wce-zip-*/*' -type f -print >"$o/staged-hover" 2>/dev/null || :
if [[ $1 == *cancel ]]''')
    (Path(sys.argv[2])/f'i{name}.sh').write_bytes(s.encode())
