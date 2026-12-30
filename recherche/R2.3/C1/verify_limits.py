"""Check instrumented runs separately from the candidate."""
import json, math, re, statistics
from verify import root,out,hashes,sha,require

for v in ("11","12"):
    d=root/v/"test-probe"
    build=root/v/"probe"
    require(hashes(d/"loaded.sha")==hashes(build/"sha256"),"probe modules")
    for n,h in hashes(build/"sha256").items():
        require(sha((build/n).read_bytes())==h,n)
    lines=lambda name:[s for s in (d/name).read_text(errors="replace").splitlines() if "PROBE" in s]
    raw=lines("phys.log")
    samples=sorted(int(l.split("ns=")[1]) for l in raw if "PROBE target=" in l)
    require(len(samples)>10,"missing timings")
    result={"n":len(samples),"median_us":statistics.median(samples)/1000,
            "p95_us":samples[math.ceil(.95*len(samples))-1]/1000,
            "loaded":hashes(d/"loaded.sha"),"samples_ns":samples}
    for case,log in (("pending-close","second.log"),("source-close","arc.log")):
        path=d/"runs"/case
        info=json.loads((path/"follow.json").read_text())
        events=lines(log)
        result[case]={"events":events,"result":info}
        if case=="pending-close":
            require(info["targetGone"] and not info["files"] and "PROBE posted close=1" in events
                    and any("cancelled pending" in s for s in events) and "PROBE dispatch" not in events,"pending")
            replies=[s for s in (path/"wire.log").read_text().splitlines() if "ClientMessage" in s and "XdndFinished" in s]
            require(len(replies)==1 and int(replies[0].split("data=")[1].split(",")[4],16)==0,"negative reply")
            result[case]["reply"]=replies[0]
        else:
            require(info["sourceGone"] and info["closed"] and info["sha"]==hashes(d/"before.sha")["test.zip"]
                    and "PROBE BadWindow request=25" in events,"source closed")
    print(v,len(samples),result["median_us"],result["p95_us"])
    (out/f"{v}-probe.json").write_text(json.dumps(result,indent=2)+"\n")
