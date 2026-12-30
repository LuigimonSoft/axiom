#!/usr/bin/env python3
"""Gate I dispatch controls; independent D oracle #8227419425."""
import errno
import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile

D=b'{"contract":"p0.2","effects":[],"inputs":["I64"],"instructions":[],"return":{"input":0},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"dispatch_public"}'
H="axc1-sha256:e6361b367489512c3b400f6f1e3b04507667924303fcbeda2bf34bff7fff71b7"
EXPECTED=b'{"base_identity":"'+H.encode()+b'","valid":true}'
USAGE=b"Usage: axiom axir validate BASE | evaluate BASE INPUT | patch BASE PATCH\n"
def reverse(value):
    if isinstance(value,dict):
        return {k:reverse(value[k]) for k in reversed(list(value))}
    if isinstance(value,list):
        return [reverse(v) for v in value]
    return value
def main():
    if not (sys.platform in ("linux","darwin") and os.name=="posix"
            and callable(getattr(os,"mkfifo",None))):
        raise SystemExit("Unsupported dispatch profile: requires Linux/Darwin POSIX with callable os.mkfifo")
    exe=str(pathlib.Path(sys.argv[1]).resolve(strict=True))
    assert len(D)==179
    assert len(EXPECTED)==109
    assert hashlib.sha256(EXPECTED).hexdigest()=="8da242da135d4e1e6bdf84093212694a263e5c783e1faae02fdbc4b09bedcb0b"
    def run(*args):
        with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
            r=subprocess.run([exe,"axir",*args],stdin=subprocess.DEVNULL,stdout=out,stderr=err,timeout=5,check=False)
            out.seek(0)
            err.seek(0)
            return subprocess.CompletedProcess(r.args,r.returncode,out.read(65537),err.read(65537))
    def valid(path,raw):
        with open(path,"wb") as f:f.write(raw)
        r=run("validate",path)
        assert (r.returncode,r.stdout,r.stderr)==(0,EXPECTED,b"")
        with open(path,"rb") as f:assert f.read()==raw
    def operational(path):
        r=run("validate",path)
        assert (r.returncode,r.stdout,r.stderr)==(1,b'{"actual_type":null,"assumptions":[],"base_identity":null,"contract":"p0.2","counterexample":null,"dependencies":[],"expected_type":null,"first_error":null,"location":null,"message_key":"INTERNAL.FAILURE","node_id":null,"outcome_class":"INTERNAL_FAILURE","phase":null,"preconditions":[],"rank":null,"rule_id":"INTERNAL.FAILURE","schema":"axir-diagnostic-v1","witness_status":"none"}',b"axiom axir: input read failed\n")
    with tempfile.TemporaryDirectory() as t:
        p=pathlib.Path(t)/"base with spaces.json"
        valid(p,D)
        raw=(json.dumps(reverse(json.loads(D)),indent=2).replace("dispatch_public",r"\u0064ispatch_public")+"\n").encode()
        valid(p,raw)
        d3_path=os.fsencode(t)+b"/axir-\xff.json"
        unavailable=0
        try:
            fixture=open(d3_path,"xb")
        except OSError as exc:
            if not (sys.platform=="darwin" and exc.errno==errno.EILSEQ
                    and (exc.filename is None or exc.filename==d3_path)):
                raise
            unavailable=1
            print(f"D3 UNAVAILABLE platform={sys.platform} profile={exe!r} path={d3_path!r} errno={exc.errno}")
        else:
            with fixture:
                assert fixture.write(D)==len(D)
            r=run("validate",d3_path)
            assert (r.returncode,r.stdout,r.stderr)==(0,EXPECTED,b"")
            with open(d3_path,"rb") as fixture:
                assert fixture.read()==D
            assert os.path.basename(d3_path) in os.listdir(os.fsencode(t))
        for args in [("validate",),("patch",p,p,p),("unknown",)]:
            r=run(*args)
            assert (r.returncode,r.stdout,r.stderr)==(1,b"",USAGE)
        operational(pathlib.Path(t)/"missing")
        operational(t)
        if os.name=="posix":
            link=pathlib.Path(t)/"link"
            link.symlink_to(p)
            operational(link)
        r=run("--help")
        assert (r.returncode,r.stdout,r.stderr)==(0,b"Experimental AXIR: axiom axir validate BASE | evaluate BASE INPUT | patch BASE PATCH\n",b"")
        if hasattr(os,"mkfifo"):
            fifo=pathlib.Path(t)/"fifo"
            os.mkfifo(fifo)
            operational(fifo)
        else:
            print("FIFO platform limitation")
    print(f"Dispatch controls: {11-unavailable} PASS / {unavailable} UNAVAILABLE")
if __name__=="__main__":main()
