"""Build explicitly unqualified development UI without depending on Git history."""
import hashlib,json,shutil,subprocess
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];S=R/'target/doctrine-preview/PITFALL';record=R/'.source-record.json'
gitless=record.exists()
if gitless:head=json.loads(record.read_text(encoding='utf-8'))['commit'];dirty=False
else:
    head=subprocess.check_output(['git','rev-parse','HEAD'],cwd=R).decode().strip();dirty=bool(subprocess.check_output(['git','status','--porcelain'],cwd=R))
if S.exists():
    assert S.resolve().parent==R.resolve()/'target/doctrine-preview';shutil.rmtree(S)
S.mkdir(parents=True)
def source(path):
    return path.read_bytes() if gitless or dirty else subprocess.check_output(['git','show',head+':'+path.relative_to(R).as_posix()],cwd=R)
for p in (B/'web').iterdir():(S/p.name).write_bytes(source(p))
shutil.copytree(B/'.cache/web',S/'pkg')
for name,path in [('LICENSE',R/'LICENSE'),('BUILD.md',B/'BUILD.md'),('SOURCE-SCOPE.md',B/'SOURCE-SCOPE.md')]:
    (S/name).write_bytes(source(path))
cases={row['label']:row for row in json.loads((B/'original-cli-controls.json').read_text(encoding='utf-8'))['cases']}
def tree(name):return {'label':'Example '+name,'files':cases[name]['files']}
examples={'compact':tree('compact invariant raw status'),'missing':tree('missing doctrine'),'retention':tree('solved retention warning'),'duplicate':tree('duplicate ID same namespace')}
def doctrine(name):return next(f['bytes']for f in cases[name]['files']if f['path']=='design/PITFALLS.md')
index='| Namespace | Type | File | Owner |\n|---|---|---|---|\n'+''.join(f'| `app` | `{kind}` | [{kind}](../docs/{name}.md) | Example maintainers |\n'for kind,name in [('principles','PRINCIPLES'),('invariants','INVARIANTS'),('pitfalls','PITFALLS')])
examples['triad']={'label':'Example triad','files':[{'path':'.pitfall/PITFALL.md','bytes':list(index.encode())},*[{'path':'docs/'+name+'.md','bytes':doctrine(case)}for name,case in [('PRINCIPLES','principle'),('INVARIANTS','heading invariant'),('PITFALLS','valid heading')]]]}
(S/'examples').mkdir()
for name,value in examples.items():(S/'examples'/f'{name}.json').write_text(json.dumps(value,ensure_ascii=False)+'\n',encoding='utf-8',newline='\n')
wasm=(S/'pkg/pitfall_doctrine_workbench_bg.wasm').read_bytes()
(S/'build.json').write_text(json.dumps({'commit':head,'dirty':dirty,'status':'Development preview; complete source/notices/replay/authenticated delivery pending','wasm_sha256':hashlib.sha256(wasm).hexdigest(),'core':json.loads((B/'.cache/core-qualification.json').read_text(encoding='utf-8'))},indent=2)+'\n',encoding='utf-8',newline='\n')
(S/'source.zip').write_text('Preview only: run package-private.py for the complete committed source ZIP.\n',encoding='utf-8')
(S/'licenses.html').write_text('<!doctype html><html lang="en"><meta charset="utf-8"><title>Preview notices</title><p>Preview only. Run package-private.py to include complete original dependency and Rust runtime notices. <a href="LICENSE">Original MIT license</a></p></html>',encoding='utf-8')
print(S)
