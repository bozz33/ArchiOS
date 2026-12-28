import copy
import json
import sys
import unittest
from pathlib import Path
sys.path.insert(0,str(Path(__file__).resolve().parents[1]))
import qualification as q

def fixture(mode):
    rows=[{"type":"meta","schema":1,"suite":q.SPEC["suite"],"pointer_bits":64,"wine_detected":mode=="wine"}]
    for name,v in q.SPEC["expected"].items():
        rows.append({"type":"case","case":name,"status":"pass","observed":v,"expected":v,"error":0})
    rows.append({"type":"metric","metric":"S08.relative_wait","elapsed_ms":100 if mode=="windows" else 120})
    rows.append({"type":"summary","failures":0})
    return rows
def parse(rows,mode):
    return q.parse_probe("\n".join(json.dumps(r) for r in rows).encode(),mode)
def report(mode):
    cases,metrics=parse(fixture(mode),mode)
    return {"schema":1,"suite":q.SPEC["suite"],"mode":mode,"scope":"hosted_ci",
            "binary_sha256":"a"*64,"runtime_version":"synthetic-not-real",
            "runs":[{"run":1,"exit_code":0,"error":None,"cases":cases,"metrics":metrics}]}

class Qualification(unittest.TestCase):
    def test_complete(self):
        r=q.compare(report("windows"),report("wine"))
        self.assertTrue(r["functional_match"])
        self.assertFalse(r["physical_certification"])
    def test_different_binaries(self):
        w=report("wine");w["binary_sha256"]="b"*64
        with self.assertRaises(q.Invalid):q.compare(report("windows"),w)
    def test_missing_both(self):
        a,b=report("windows"),report("wine")
        for x in (a,b):del x["runs"][0]["cases"]["S01.create"]
        self.assertFalse(q.compare(a,b)["functional_match"])
    def test_same_failure_not_pass(self):
        a,b=report("windows"),report("wine")
        for x in (a,b):
            x["runs"][0]["cases"]["S01.create"].update(observed=0,status="fail",error=5)
        self.assertFalse(q.compare(a,b)["functional_match"])
    def test_different_error(self):
        w=report("wine");w["runs"][0]["cases"]["S01.create"].update(observed=0,status="fail",error=5)
        self.assertFalse(q.compare(report("windows"),w)["functional_match"])
    def test_timeout_exit(self):
        w=report("wine");w["runs"][0]["exit_code"]=None
        self.assertFalse(q.compare(report("windows"),w)["functional_match"])
    def test_summary_missing(self):
        with self.assertRaises(q.Invalid):parse(fixture("wine")[:-1],"wine")
    def test_wrong_runtime(self):
        with self.assertRaises(q.Invalid):parse(fixture("windows"),"wine")
    def test_duplicate_case(self):
        rows=fixture("wine");rows.insert(1,rows[1])
        with self.assertRaises(q.Invalid):parse(rows,"wine")
    def test_wrong_expected(self):
        rows=fixture("wine");rows[1]["expected"]=999
        with self.assertRaises(q.Invalid):parse(rows,"wine")
    def test_nonfinite(self):
        with self.assertRaises(q.Invalid):q.loads('{"elapsed_ms":NaN}')
    def test_duplicate_json(self):
        with self.assertRaises(q.Invalid):q.loads('{"a":1,"a":2}')
    def test_boolean_not_int(self):
        rows=fixture("wine");rows[1]["observed"]=True
        with self.assertRaises(q.Invalid):parse(rows,"wine")
    def test_inconsistent_status(self):
        rows=fixture("wine");rows[1]["error"]=5
        with self.assertRaises(q.Invalid):parse(rows,"wine")
    def test_summary_mismatch(self):
        rows=fixture("wine");rows[-1]["failures"]=1
        with self.assertRaises(q.Invalid):parse(rows,"wine")
    def test_mismatched_repeats(self):
        w=report("wine");x=copy.deepcopy(w["runs"][0]);x["run"]=2;w["runs"].append(x)
        with self.assertRaises(q.Invalid):q.compare(report("windows"),w)
    def test_wrong_scope(self):
        w=report("wine");w["scope"]="certified"
        with self.assertRaises(q.Invalid):q.compare(report("windows"),w)
    def test_metric_separate(self):
        r=q.compare(report("windows"),report("wine"))
        self.assertTrue(r["functional_match"])
        self.assertNotEqual(r["runs"][0]["windows_metrics_ms"],r["runs"][0]["wine_metrics_ms"])
    def test_corrupt_report(self):
        w=report("wine");w["runs"][0]["cases"]["S01.create"]["expected"]=0
        with self.assertRaises(q.Invalid):q.compare(report("windows"),w)
if __name__=="__main__":unittest.main(verbosity=2)
