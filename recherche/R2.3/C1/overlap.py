"""Try a second XDND gesture while the original confirmation is open."""
from replay import *

position("test.zip",0)
position("^pc$",655)
xd("windowactivate",win("test.zip"))
first=drag("double-first",(953,117,315,230),"arc.log","wire.log")
dialog=win("^Confirm File Copy$")
second=drag("double-next",(953,117,315,230),"arc.log","wire.log")
after=windows("^Confirm File Copy$")
if after==[dialog]:
    xd("windowactivate",dialog,"mousemove",575,370,"click",1,"key","Escape")
    time.sleep(1)
result=dict(dialog=dialog,after=after,remaining=windows("^Confirm File Copy$"),
            sha=digest((run/"archive/test.zip").read_bytes()))
(second/"follow.json").write_text(json.dumps(result,indent=2))
print(result)
