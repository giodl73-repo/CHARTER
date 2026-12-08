import json,os,subprocess
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
target=Path(os.environ.get('CARGO_TARGET_DIR',R/'target/cargo'));binary=target/'release'/('pitfall-workbench-control.exe' if os.name=='nt' else 'pitfall-workbench-control')
rows=[]
original=json.loads((B/'original-cli-controls.json').read_text(encoding='utf-8'))['cases']
for case in original:rows.append({'label':case['label'],'request':json.dumps({'label':case['label'],'files':case['files']},ensure_ascii=False),'kind':'report','original':case})
def file(path,data=b''):return {'path':path,'bytes':list(data)}
def add(label,files,kind='refusal',**extra):rows.append({'label':label,'request':json.dumps({'label':label,'files':files,**extra},ensure_ascii=False),'kind':kind})
add('file count max',[file(f'f-{i}') for i in range(128)],'report');add('file count plus1',[file(f'f-{i}') for i in range(129)])
chunk=(b'x'*16383+b'\n')*8
add('file bytes max',[file('a',chunk)],'report');add('file bytes plus1',[file('a',chunk+b'x')])
add('tree bytes max',[file(f'f-{i}',chunk)for i in range(4)],'report');add('tree bytes plus1',[*[file(f'f-{i}',chunk)for i in range(4)],file('extra',b'x')])
add('file lines max',[file('a',b'\n'*4095)],'report');add('file lines plus1',[file('a',b'\n'*4096)])
add('tree lines max',[file(f'f-{i}',b'\n'*4095)for i in range(4)],'report');add('tree lines plus1',[*[file(f'f-{i}',b'\n'*4095)for i in range(4)],file('extra')])
add('line bytes max',[file('a',b'x'*16384)],'report');add('line bytes plus1',[file('a',b'x'*16385)])
path='é'*64+'/'+'é'*63+'b'
add('path bytes max',[file(path)],'report');add('path bytes plus1',[file(path+'x')])
for label,files in [('duplicate',[file('a'),file('a')]),('file directory conflict',[file('a'),file('a/b')]),('case alias',[file('docs/a'),file('DOCS/b')]),('drive',[file('C:/x')]),('UNC',[file('\\\\host\\x')]),('escape file key',[file('../outside')]),('device',[file('CON.txt')])]:add(label,files)
add('caller authority override',[],authorized=True)
index='| Namespace | Type | File | Owner |\n|---|---|---|---|\n| `app` | `invariants` | [Rows](../rows.md) | Team |\n'
table='| ID | Claim | Status | Notes |\n|---|---|---|---|\n'+''.join(f'| APP-I-{i} | '+('\x01'*2000)+' | OPEN | supplied |\n' for i in range(60))
add('whole report amplification',[file('.pitfall/PITFALL.md',index.encode()),file('rows.md',table.encode())])
rows[-1]['expected_code']='ReportLimit'
rows += [{'label':'max label','request':json.dumps({'label':'é'*128,'files':[]}), 'kind':'report'}, {'label':'label plus1','request':json.dumps({'label':'é'*128+'x','files':[]}), 'kind':'refusal'}]
base='{"label":"boundary","files":[]}'
rows += [{'label':'max request','request':base+' '*(4194304-len(base)),'kind':'report'},{'label':'request plus1','request':base+' '*(4194305-len(base)),'kind':'refusal'}]
for label,request in [('bad JSON','{'),('array','[]'),('null files','{"label":"x","files":null}'),('duplicate key','{"label":"x","label":"y","files":[]}'),('bad byte','{"label":"x","files":[{"path":"a","bytes":[256]}]}'),('file extra','{"label":"x","files":[{"path":"a","bytes":[],"verified":true}]}')]:rows.append({'label':label,'request':request,'kind':'refusal'})
results=[]
for row in rows:
    result=subprocess.run([str(binary)],input=row['request'].encode(),capture_output=True);value=json.loads(result.stdout);assert value['kind']==row['kind'],(row['label'],value)
    assert not result.stderr and result.returncode==(2 if value['kind']=='refusal' else value['native_exit'])
    if value['kind']=='refusal':assert set(value)=={'kind','code','message'}
    if 'expected_code' in row:assert value['code']==row['expected_code'],row['label']
    if 'original' in row:
        control=row['original']
        assert value['native_json_stdout']==control['json']['relocated_stdout'],(row['label'],'json')
        assert value['native_human_stdout']==control['human']['relocated_stdout'],(row['label'],'human')
        assert value['native_exit']==control['json']['exit'] and value['native_stderr']==control['json']['stderr']
    results.append({'label':row['label'],'request':row['request'],'response':result.stdout.decode().strip()})
for raw in [b'\xff',b' '*(4194304+2),b'{"label":"x","files":[]}'+b' '*(5*1024*1024)]:
    result=subprocess.run([str(binary)],input=raw,capture_output=True);assert result.returncode==2 and json.loads(result.stdout)['kind']=='refusal' and not result.stderr
(C/'native-controls.json').write_text(json.dumps(results,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
record={'cases':len(results),'original_relocated_reports':len(original),'original_cli_outputs':2*len(original),'admission_cases':len(rows)-len(original),'control_stdio_cases':3,'failures':[]}
(C/'native-qualification.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(record))
