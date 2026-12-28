#!/usr/bin/env python3
"""R1-S strict harness. Local, explicit execution of one verified PE only.
No upload, package installation, privilege elevation or backend inference.
A CI/VM smoke result is not physical hardware certification.
"""
import argparse
import hashlib
import json
import os
import platform
import re
import shutil
import subprocess
import sys
from pathlib import Path

SPEC = json.loads(Path(__file__).with_name("suite_spec.json").read_text(encoding="utf-8"))
LIMIT = 1024 * 1024
SCOPES = {"hosted_ci", "lab_vm", "physical_unverified"}
HEX = re.compile(r"[0-9a-f]{64}")

class Invalid(ValueError):
    pass

def unique(pairs):
    result = {}
    for k, v in pairs:
        if k in result:
            raise Invalid("duplicate JSON key")
        result[k] = v
    return result

def no_constant(v):
    raise Invalid("non-finite JSON")
def loads(s):
    return json.loads(s, object_pairs_hook=unique, parse_constant=no_constant)
def read(path):
    with Path(path).open("rb") as f:
        data = f.read(LIMIT + 1)
    if len(data) > LIMIT:
        raise Invalid("report too large")
    return loads(data.decode("utf-8-sig"))
def uint(x):
    return type(x) is int and 0 <= x <= 0xffffffff
def sha256(path):
    with Path(path).open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()
def dump(path, data):
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=True, allow_nan=False)+"\n", encoding="utf-8")
def parse_probe(raw, mode):
    if len(raw) > LIMIT:
        raise Invalid("probe output too large")
    rows = [loads(line) for line in raw.decode("utf-8-sig").splitlines() if line.strip()]
    if len(rows) < 2 or not all(isinstance(r, dict) for r in rows):
        raise Invalid("missing records")
    meta, summary = rows[0], rows[-1]
    if meta != {"type":"meta","schema":1,"suite":SPEC["suite"],"pointer_bits":64,"wine_detected":mode=="wine"}:
        raise Invalid("probe metadata or execution mode mismatch")
    if set(summary) != {"type","failures"} or summary["type"]!="summary" or not uint(summary["failures"]):
        raise Invalid("missing final summary")
    cases, metrics = {}, {}
    for r in rows[1:-1]:
        if r.get("type")=="metric":
            if (set(r)!={"type","metric","elapsed_ms"} or
                r["metric"] not in SPEC["diagnostic_metrics"] or r["metric"] in metrics or
                not uint(r["elapsed_ms"])):
                raise Invalid("invalid/duplicate metric")
            metrics[r["metric"]]=r["elapsed_ms"]
        elif r.get("type")=="case":
            if set(r)!={"type","case","status","observed","expected","error"}:
                raise Invalid("invalid case keys")
            name=r["case"]
            if not isinstance(name,str) or name not in SPEC["expected"] or name in cases:
                raise Invalid("unknown/duplicate case")
            if not all(uint(r[k]) for k in ("observed","expected","error")):
                raise Invalid("invalid integer")
            if r["expected"] != SPEC["expected"][name]:
                raise Invalid("contract expected value mismatch")
            ok=r["observed"]==r["expected"] and r["error"]==0
            if r["status"]!=("pass" if ok else "fail"):
                raise Invalid("inconsistent status")
            cases[name]=r
        else:
            raise Invalid("unknown record type")
    if sum(x["status"]=="fail" for x in cases.values()) != summary["failures"]:
        raise Invalid("summary mismatch")
    return cases, metrics
def execute(args):
    exe=Path(args.exe).resolve()
    if not exe.is_file() or not HEX.fullmatch(args.sha256) or sha256(exe)!=args.sha256:
        raise Invalid("binary missing or SHA256 differs from trusted manifest")
    if args.mode=="windows":
        if os.name!="nt":
            raise Invalid("Windows mode requires Windows")
        cmd=[str(exe)]
        version=platform.version()
    else:
        if platform.system()!="Linux":
            raise Invalid("Wine mode requires Linux")
        wine=shutil.which("wine")
        if not wine or not os.getenv("WINEPREFIX"):
            raise Invalid("Wine and explicit WINEPREFIX required")
        version=subprocess.run([wine,"--version"],capture_output=True,check=True,text=True,timeout=15).stdout.strip()
        cmd=[wine,str(exe)]
    out=Path(args.out)
    out.mkdir(parents=True,exist_ok=False)
    report={"schema":1,"suite":SPEC["suite"],"mode":args.mode,"scope":args.scope,
            "binary_sha256":args.sha256,"host_system":platform.system(),
            "host_release":platform.release(),"host_architecture":platform.machine(),
            "runtime_version":version,"ntsync_device_visible":Path("/dev/ntsync").exists() if args.mode=="wine" else None,
            "ntsync_path_proven":False,"runs":[]}
    for i in range(1,args.repeat+1):
        try:
            p=subprocess.run(cmd,capture_output=True,timeout=60,check=False)
            raw, stderr, exitcode=p.stdout,p.stderr,p.returncode
        except subprocess.TimeoutExpired as e:
            raw,stderr,exitcode=e.stdout or b"",e.stderr or b"",None
        (out/f"run{i}.jsonl").write_bytes(raw[:LIMIT])
        (out/f"run{i}.stderr.txt").write_bytes(stderr[:LIMIT])
        row={"run":i,"exit_code":exitcode,"cases":{},"metrics":{},"error":None}
        try:
            cases,metrics=parse_probe(raw,args.mode)
            row.update(cases=cases,metrics=metrics)
        except (Invalid,UnicodeError,ValueError,TypeError) as e:
            row["error"]=str(e)
        report["runs"].append(row)
    dump(out/"report.json",report)
    return 0 if all(valid_run(r) for r in report["runs"]) else 1
def valid_run(r):
    return (r.get("error") is None and r.get("exit_code")==0 and
            set(r.get("cases",{}))==set(SPEC["cases"]) and
            all(c["status"]=="pass" for c in r["cases"].values()))
def validate_report(doc,mode):
    if not isinstance(doc,dict) or doc.get("schema")!=1 or doc.get("suite")!=SPEC["suite"] or doc.get("mode")!=mode:
        raise Invalid("report schema/mode mismatch")
    if doc.get("scope") not in SCOPES or not isinstance(doc.get("binary_sha256"),str) or not HEX.fullmatch(doc["binary_sha256"]):
        raise Invalid("scope/digest invalid")
    if not isinstance(doc.get("runtime_version"),str) or not doc["runtime_version"].strip():
        raise Invalid("runtime missing")
    runs=doc.get("runs")
    if not isinstance(runs,list) or not 1<=len(runs)<=3:
        raise Invalid("invalid repetition count")
    for i,r in enumerate(runs,1):
        if (not isinstance(r,dict) or r.get("run")!=i or
            not isinstance(r.get("cases"),dict) or not isinstance(r.get("metrics"),dict) or
            (r.get("error") is not None and not isinstance(r.get("error"),str))):
            raise Invalid("invalid run")
        for name,c in r["cases"].items():
            if (not isinstance(c,dict) or set(c)!={"type","case","status","observed","expected","error"} or
                name not in SPEC["expected"] or c["case"]!=name or c["type"]!="case" or
                not all(uint(c[k]) for k in ("observed","expected","error")) or c["expected"]!=SPEC["expected"][name] or
                c["status"]!=("pass" if c["observed"]==c["expected"] and c["error"]==0 else "fail")):
                raise Invalid("corrupt case")
        if any(k not in SPEC["diagnostic_metrics"] or not uint(v) for k,v in r["metrics"].items()):
            raise Invalid("corrupt metrics")
    return doc
def compare(windows,wine):
    a,b=validate_report(windows,"windows"),validate_report(wine,"wine")
    if a["binary_sha256"]!=b["binary_sha256"]:
        raise Invalid("different PE binaries")
    if len(a["runs"])!=len(b["runs"]):
        raise Invalid("different repetition counts")
    rows=[]
    for left,right in zip(a["runs"],b["runs"]):
        cases=[]
        for name in SPEC["cases"]:
            x,y=left["cases"].get(name),right["cases"].get(name)
            state=("MISSING" if x is None or y is None else "DIFF" if x!=y else
                   "MATCH_PASS" if x["status"]=="pass" else "MATCH_FAIL")
            cases.append({"case":name,"state":state,"windows":x,"wine":y})
        rows.append({"run":left["run"],"cases":cases,
                     "windows_metrics_ms":left["metrics"],"wine_metrics_ms":right["metrics"],
                     "complete_pass":valid_run(left) and valid_run(right) and all(c["state"]=="MATCH_PASS" for c in cases)})
    passing=all(r["complete_pass"] for r in rows)
    return {"schema":1,"suite":SPEC["suite"],"binary_sha256":a["binary_sha256"],
            "windows_scope":a["scope"],"wine_scope":b["scope"],
            "windows_version":a["runtime_version"],"wine_version":b["runtime_version"],
            "repetitions":len(rows),"case_count_per_run":len(SPEC["cases"]),"functional_match":passing,
            "S12":"not_qualified: actual backend selection not established",
            "physical_certification":False,"performance_certification":False,
            "timing_policy":"diagnostics only, no tolerance or timing gate calibrated",
            "runs":rows}
def main():
    p=argparse.ArgumentParser(description=__doc__)
    sub=p.add_subparsers(dest="command",required=True)
    run=sub.add_parser("run")
    run.add_argument("--mode",choices=["windows","wine"],required=True)
    run.add_argument("--scope",choices=sorted(SCOPES),required=True)
    run.add_argument("--exe",required=True)
    run.add_argument("--sha256",required=True)
    run.add_argument("--repeat",type=int,choices=[1,2,3],default=3)
    run.add_argument("--out",required=True)
    comp=sub.add_parser("compare")
    comp.add_argument("--windows",required=True)
    comp.add_argument("--wine",required=True)
    comp.add_argument("--out",required=True)
    args=p.parse_args()
    try:
        if args.command=="run":return execute(args)
        result=compare(read(args.windows),read(args.wine))
        dump(args.out,result)
        print("FUNCTIONAL_MATCH",result["functional_match"],"REPETITIONS",result["repetitions"])
        return 0 if result["functional_match"] else 1
    except (Invalid,OSError,ValueError,TypeError,subprocess.SubprocessError) as e:
        print("REFUSED:",e,file=sys.stderr)
        return 2
if __name__=="__main__":
    sys.exit(main())
