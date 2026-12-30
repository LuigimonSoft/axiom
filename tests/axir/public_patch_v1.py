#!/usr/bin/env python3
"""PUB-P freeze #8215503251 + #8215749738; source preparation only."""
import copy
import hashlib
import json
import pathlib
import subprocess
import sys
import tempfile

F=json.loads('{"contract":"p0.2","effects":[],"inputs":["I64","I64","I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"a","op":"checked.add","type":"I64"},{"args":[{"node":"a"},{"input":2}],"id":"b","op":"checked.mul","type":"I64"},{"args":[{"input":1},{"input":3}],"id":"c","op":"checked.sub","type":"I64"},{"args":[{"node":"b"},{"node":"c"}],"id":"d","op":"checked.add","type":"I64"}],"return":{"node":"d"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"public_fan"}')
def enc(v):
    return json.dumps(v,sort_keys=True,separators=(",",":"),ensure_ascii=True).encode("ascii")
def h(v):
    b=enc(v)
    return "axc1-sha256:"+hashlib.sha256(b"axc/1\0axir.p0.structural\0"+len(b).to_bytes(8,"big")+b).hexdigest()
def change(b,edits):
    c=copy.deepcopy(b)
    for i,new in edits:
        c["instructions"][i]=copy.deepcopy(new)
    return c
def edit(b,i,new):
    return dict(path=f"/instructions/{i}",old=copy.deepcopy(b["instructions"][i]),new=copy.deepcopy(new))
G=["/contract","/effects","/inputs","/instructions","/return","/return_type","/schema","/unit","@limits/p0.2"]
R=sorted(G+[f"/inputs/{i}" for i in range(4)]+[f"/instructions/{i}" for i in range(4)])
R5=sorted(R+["/inputs/4"])
W0=["/instructions/0"]
W02=["/instructions/0","/instructions/2"]
A=dict(F["instructions"][0],op="checked.sub")
C=dict(F["instructions"][2],op="checked.add")
FA=change(F,[(0,A)])
FAC=change(F,[(0,A),(2,C)])
F5=copy.deepcopy(F)
F5["inputs"].append("I64")
A5=copy.deepcopy(A)
A5["args"][1]={"input":4}
F5A=change(F5,[(0,A5)])
def p(b,edits,r,w,expected):
    return dict(assumptions=[],base_identity=h(b),contract="p0.2",edits=edits,evidence_refs=[],
        expected_candidate_identity=expected,intent="repair",preconditions=[],read_set=list(r),
        requested_review="independent",schema="axir-patch-v1",write_set=list(w))
P=p(F,[edit(F,0,A)],R,W0,h(FA))
P5=p(F5,[edit(F5,0,A5)],R5,W0,h(F5A))
P7=p(F,[edit(F,0,A),edit(F,2,C)],R,W02,h(FAC))
def success(b,c):
    return dict(base_identity=h(b),candidate=c,candidate_identity=h(c),disposition="STRUCTURAL_CANDIDATE")
def diag(b,rule,rank,pointer,node=None):
    runtime=rule.startswith("EVAL.")
    return dict(actual_type=None,assumptions=[],base_identity=h(b),contract="p0.2",
        counterexample=None,dependencies=[],expected_type=None,first_error=rank[2] if runtime else None,
        location=dict(doc="base" if runtime else "patch",pointer=pointer,space="canonical"),
        message_key=rule,node_id=node,outcome_class="PROGRAM_ERROR" if runtime else "PATCH_REJECTED",
        phase=rank[1],preconditions=[],rank=rank,rule_id=rule,schema="axir-diagnostic-v1",witness_status="none")
def rejected(b,rule,stage,check,pointer):
    return diag(b,rule,[1,10,stage,check],pointer)
def cases():
    yield "P01",F,P,0,success(F,FA)
    q=dict(P,base_identity=h(FA))
    yield "P02",F,q,2,rejected(F,"PATCH.STALE",1,1,"/base_identity")
    q=copy.deepcopy(P7);q["expected_candidate_identity"]=None;q["edits"][1]["old"]["op"]="checked.mul"
    yield "P03",F,q,2,rejected(F,"PATCH.OLD",3,2,"/edits/1/old")
    q=dict(P,read_set=[x for x in R if x!="/instructions/2"])
    yield "P04",F,q,2,rejected(F,"PATCH.CLOSURE",5,1,"/read_set")
    yield "P05",F5,P5,0,success(F5,F5A)
    q=dict(P5,read_set=[x for x in R5 if x!="/inputs/4"])
    yield "P05b",F5,q,2,rejected(F5,"PATCH.CLOSURE",5,1,"/read_set")
    yield "P06",F,P,0,success(F,FA)
    yield "P07",F,P7,0,success(F,FAC)
    yield "P08",F,dict(P,expected_candidate_identity=h(F)),2,rejected(F,"PATCH.IDENTITY",7,1,"/expected_candidate_identity")
    f=dict(facet="/instructions/0",expected=F["instructions"][0],status="assumed")
    yield "P09",F,dict(P,preconditions=[f]),2,rejected(F,"PATCH.PRECONDITION",6,1,"/preconditions/0")
    f=dict(f,status="checked")
    yield "P10",F,dict(P,preconditions=[f]),0,success(F,FA)
    yield "P11",F,dict(P,preconditions=[dict(f,expected=A)]),2,rejected(F,"PATCH.PRECONDITION",6,1,"/preconditions/0")
    yield "P12",F,dict(P,write_set=[]),2,rejected(F,"PATCH.CLOSURE",5,2,"/write_set")
    yield "P13",F,dict(P,edits=[edit(F,0,A),edit(F,0,A)]),2,rejected(F,"PATCH.CONFLICT",2,4,"/edits/1/path")
# Values independently frozen by Vega; other failure ranks await review of table.
PIN={
    "P01":(745,"ac99df09a8d30faeb9e9ec1b0aae7d87d43279c5e01277d8a7366aa9e55cbd39"),
    "P04":(505,"7a8b74ef1e0acef42e7c607e120a901467afdb0bad2aeceb3c632d5666a14d87"),
    "P05":(751,"c94118eeeee53eef0b93b8d2817d417bf862cd5b5d878b780e4830914ef564b3"),
    "P05b":(505,"b3cb3aba072c144dcdc1dd16d6b9f9c4ffc00fa79693e2f8b0e6af5f2dd0bf0c"),
    "P07":(745,"9acf9667add5a1a4ee8744422eb30eab2835fe6fb7c05898201fee9f6e372a8b"),
    "P12":(506,"70d5115cb47400c26a73c5815409fdd3f94811f9dd3e9fa19484baa6f925f369")
}
PIN["P06"]=PIN["P10"]=PIN["P01"]
def check(exe,root,name,verb,values,code,expected):
    d=root/name;d.mkdir()
    paths=[d/f"arg{i}" for i in range(len(values))]
    originals=[enc(v) for v in values]
    for path,b in zip(paths,originals):path.write_bytes(b)
    target=enc(expected)
    if name in PIN and (len(target),hashlib.sha256(target).hexdigest())!=PIN[name]:
        raise SystemExit(f"{name} independent payload pin mismatch")
    with (d/"stdout").open("wb") as out,(d/"stderr").open("wb") as err:
        r=subprocess.run([exe,"axir",verb,*map(str,paths)],stdin=subprocess.DEVNULL,stdout=out,stderr=err,timeout=5,check=False)
    with (d/"stdout").open("rb") as out,(d/"stderr").open("rb") as err:
        got,errors=out.read(1114113),err.read(65537)
    if (r.returncode,got,errors)!=(code,target,b""):
        raise SystemExit(f"{name} FAIL exit={r.returncode} stdout={got[:4096]!r} stderr={errors[:4096]!r}")
    if [x.read_bytes() for x in paths]!=originals:
        raise SystemExit(f"{name} mutated files")
    print(f"{name} PASS stdout_sha256={hashlib.sha256(got).hexdigest()}",flush=True)
def main():
    if len(sys.argv)!=2:raise SystemExit("usage: public_patch_v1.py BINARY")
    exe=str(pathlib.Path(sys.argv[1]).resolve(strict=True))
    with tempfile.TemporaryDirectory(prefix="axir-pub-p-") as tmp:
        root=pathlib.Path(tmp)
        for name,b,delta,code,expected in cases():
            check(exe,root,name,"patch",[b,delta],code,expected)
        normal=["2","3","4","1"];extra=normal+["7"]
        edge=["9223372036854775807","-1","1","0"]
        for name,b,i,n in [
            ("F-normal",F,normal,"22"),("FA-normal",FA,normal,"-2"),("FAC-normal",FAC,normal,"0"),
            ("F5-normal",F5,extra,"22"),("F5A-normal",F5A,extra,"-18"),
            ("F-edge",F,edge,"9223372036854775805")]:
            check(exe,root,name,"evaluate",[b,i],0,dict(ok=n))
        check(exe,root,"FA-edge","evaluate",[FA,edge],2,diag(FA,"EVAL.OVERFLOW",[0,9,0,1],"/instructions/0","a"))
    print("14 patch + 7 separate evaluate cases PASS",flush=True)
if __name__=="__main__":main()
