"""Capture original CLI twice; retain raw bytes plus explicit root-only relocation."""
import argparse,copy,hashlib,json,subprocess,tempfile
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];P=B/'original-cli-controls.json'
p=argparse.ArgumentParser();p.add_argument('--binary',required=True,type=Path);p.add_argument('--freeze',action='store_true');a=p.parse_args();binary=a.binary.resolve()
HEADER='# Index\n\n| Namespace | Type | File | Owner |\n|---|---|---|---|\n'
ROW='| `app` | `pitfalls` | [Pitfalls](../design/PITFALLS.md) | Team |\n'
DOCTRINE='# Pitfalls\n\n## APP-PF-01: Hidden fallback\n\n**Pattern:** Failure becomes success.\n\n**Domain:** Error handling.\n\n**Why it is hard to catch:** The result looks successful.\n\n**Structural solution:** Return a typed error.\n\n**Status:** SOLVED\n\n**Test:** tests/errors.rs\n'
def cases():
    base={'.pitfall/PITFALL.md':(HEADER+ROW).encode(),'design/PITFALLS.md':DOCTRINE.encode()}; rows=[]
    def add(label,files):rows.append({'label':label,'files':[{'path':k,'bytes':list(v)}for k,v in sorted(files.items())]})
    def doc(label,text):f=dict(base);f['design/PITFALLS.md']=text.encode();add(label,f)
    def index(label,text,files=None):f=dict(base if files is None else files);f['.pitfall/PITFALL.md']=text.encode();add(label,f)
    add('valid heading',base);add('missing index',{});add('invalid UTF8 index',{'.pitfall/PITFALL.md':b'\xff'});index('empty registry','# Index\n')
    index('unknown type',HEADER+ROW.replace('`pitfalls`','`rubrics`'))
    index('escape',HEADER+ROW.replace('../design/PITFALLS.md','../../outside.md'))
    index('duplicate path',HEADER+ROW+ROW)
    add('missing doctrine',{'.pitfall/PITFALL.md':(HEADER+ROW).encode()})
    f=dict(base);f['design/PITFALLS.md']=b'\xff';add('invalid UTF8 doctrine',f)
    doc('no stable ID','# Pitfalls\n\nnot an entry\n');doc('missing required fields','## APP-PF-01: Vague\n')
    f=dict(base);f['.pitfall/PITFALL.md']=(HEADER+ROW+ROW.replace('PITFALLS.md','MORE.md')).encode();f['design/MORE.md']=f['design/PITFALLS.md'];add('duplicate ID same namespace',f)
    f=copy.deepcopy(f);f['.pitfall/PITFALL.md']=(HEADER+ROW+ROW.replace('`app`','`other`').replace('PITFALLS.md','MORE.md')).encode();add('same ID distinct namespaces',f)
    doc('multiline aliases',DOCTRINE.replace(': Hidden fallback',' — Hidden fallback').replace('**Pattern:** Failure becomes success.','**Description:** Failure becomes\nsuccess.').replace('**Structural solution:** Return a typed error.','**Structural solution required:** Return a typed\nerror.').replace('**Test:**','**Test required:**').replace('**Status:** SOLVED','**Status**: SOLVED in validation'))
    doc('no optional context',DOCTRINE.replace('**Domain:** Error handling.\n\n','').replace('**Why it is hard to catch:** The result looks successful.\n\n',''))
    doc('no evidence',DOCTRINE.replace('**Test:** tests/errors.rs\n','').replace('SOLVED','OPEN'))
    doc('solved retention warning',DOCTRINE.replace('**Test:** tests/errors.rs\n',''))
    doc('superseded translation',DOCTRINE.replace('SOLVED','SUPERSEDED').replace('**Test:** tests/errors.rs','**Translation note:** APP-PF-02 retains this failure memory.'))
    doc('raw local status',DOCTRINE.replace('SOLVED','LOCALLY HELD'))
    doc('invalid lifecycle for kind',DOCTRINE.replace('SOLVED','VERIFIED'))
    doc('CRLF',DOCTRINE.replace('\n','\r\n'));doc('BOM','\ufeff'+DOCTRINE)
    doc('inert text',DOCTRINE.replace('Hidden fallback','<img src=x onerror=alert(1)>').replace('tests/errors.rs','https://invalid.example/evidence'))
    for label,kind,text in [('principle','principles','## APP-P-01: Fail visibly\n\n**Decision rule:** Return typed errors.\n\n**Test:** supplied, not executed.\n'),('principle missing rule','principles','## APP-P-01: Vague\n'),('heading invariant','invariants','## APP-I-01: Errors visible\n\n**Claim:** No fallback.\n\n**Why it matters:** Prevent false success.\n\n**Status:** ENFORCED but OPEN\n\n**Enforcement:** Return type.\n'),('compact invariant raw status','invariants','| ID | Invariant | Status | Notes |\n|---|---|---|---|\n| APP-I-1 | No fallback. | HOLDS | supplied test |\n'),('compact missing notes','invariants','| ID | Claim | Status |\n|---|---|---|\n| APP-I-1 | No fallback. | OPEN |\n')]:
        f=dict(base);f['design/PITFALLS.md']=text.encode();index(label,HEADER+ROW.replace('`pitfalls`','`'+kind+'`'),f)
    index('lexical alias duplicate',HEADER+ROW+ROW.replace('../design/','../design/./'))
    index('missing registry literal anchor',HEADER+ROW.replace('.md)', '.md#section)'))
    index('Unicode filename',HEADER+ROW.replace('PITFALLS.md','失敗.md'),{'.pitfall/PITFALL.md':b'', 'design/失敗.md':DOCTRINE.encode()})
    return rows
def capture(rows,temp):
    results=[]
    for number,row in enumerate(rows):
        root=temp/f'case-{number}';root.mkdir(exist_ok=True)
        for file in row['files']:
            path=root/file['path'];assert path.resolve().is_relative_to(root.resolve());path.parent.mkdir(parents=True,exist_ok=True);path.write_bytes(bytes(file['bytes']))
        item=copy.deepcopy(row); actual_root=None
        for fmt in ['json','human']:
            result=subprocess.run([str(binary),str(root),'--format',fmt],capture_output=True);assert result.returncode in [0,1] and not result.stderr
            stdout=result.stdout.decode().replace('\r\n','\n')
            if fmt=='json':
                parsed=json.loads(stdout);actual_root=parsed[0]['root'];needle='"root": '+json.dumps(actual_root,ensure_ascii=False);assert stdout.count(needle)==1
                relocated=stdout.replace(needle,'"root": "/workspace"',1)
            else:relocated=stdout.replace('OK '+actual_root+'\n','OK /workspace\n')
            item[fmt]={'stdout':stdout,'stderr':'','exit':result.returncode,'relocated_stdout':relocated}
        results.append(item)
    return results
if a.freeze:
    assert not P.exists();rows=cases()
    with tempfile.TemporaryDirectory(prefix='pitfall original CLI ') as temp:
        first=capture(rows,Path(temp));assert first==capture(rows,Path(temp))
    P.write_text(json.dumps({'original_commit':'24d9d05626056aee143a0439f3f7db11c588da04','relocation':'Only report.root and human OK root become /workspace; every other output byte remains unchanged.','cases':first},ensure_ascii=False,indent=2)+'\n',encoding='utf-8',newline='\n')
    print('Frozen twice:',len(first)*2,'CLI outputs;',hashlib.sha256(P.read_bytes()).hexdigest())
else:
    expected=json.loads(P.read_text(encoding='utf-8'))['cases']
    with tempfile.TemporaryDirectory(prefix='pitfall recapture CLI ') as temp:actual=capture(expected,Path(temp))
    for current,original in zip(actual,expected):
        for fmt in ['json','human']:
            for key in ['relocated_stdout','stderr','exit']:assert current[fmt][key]==original[fmt][key],(original['label'],fmt,key)
    print('Original CLI relocated outputs still match:',len(actual)*2)
