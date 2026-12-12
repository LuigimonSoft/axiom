#!/usr/bin/env python3
"""Compare Rust outputs with a Tesela JSONL reference; Python is transport only."""
import argparse, hashlib, json, pathlib, subprocess, sys

def load(path):
    rows = [json.loads(s) for s in path.read_text(encoding='utf-8').splitlines() if s]
    ids = [r['id'] for r in rows]
    if any(type(i) is not int for i in ids) or len(set(ids)) != len(ids):
        raise ValueError('invalid or duplicate IDs')
    return rows

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('cases', type=pathlib.Path)
    p.add_argument('reference', type=pathlib.Path)
    p.add_argument('--binary', default='target/release/axiom')
    p.add_argument('--output', type=pathlib.Path, default=pathlib.Path('axiom-results.jsonl'))
    a = p.parse_args()
    cases, reference = load(a.cases), load(a.reference)
    if a.output.resolve() in (a.cases.resolve(), a.reference.resolve()):
        raise ValueError('output must not overwrite inputs')
    expected = {r['id']:r for r in reference}
    if set(expected) != {r['id'] for r in cases}: raise ValueError('reference IDs differ')
    payload = ''.join('\t'.join(c.get(k,'').encode('utf-8').hex() for k in ('op','a','b'))+'\n' for c in cases)
    result = subprocess.run([a.binary,'wire'],input=payload,text=True,capture_output=True,check=True)
    lines = result.stdout.splitlines()
    if len(lines) != len(cases): raise ValueError('result count differs')
    mismatches = 0
    with a.output.open('w',encoding='utf-8',newline='\n') as out:
        for c,line in zip(cases,lines):
            key,value = line.split('\t')
            if key not in ('ok','err'): raise ValueError('invalid result')
            row = {'id':c['id'],key:value}
            out.write(json.dumps(row,separators=(',',':'))+'\n')
            if row != expected[c['id']]:
                mismatches += 1
                print(json.dumps({'case':c,'actual':row,'expected':expected[c['id']]}),file=sys.stderr)
    print(json.dumps({'cases':len(cases),'divergences':mismatches,'cases_sha256':hashlib.sha256(a.cases.read_bytes()).hexdigest(),'results_sha256':hashlib.sha256(a.output.read_bytes()).hexdigest()}))
    return int(mismatches != 0)
if __name__ == '__main__': sys.exit(main())
