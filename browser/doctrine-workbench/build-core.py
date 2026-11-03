import argparse,hashlib,json,os,re,subprocess
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];C=B/'.cache';C.mkdir(exist_ok=True)
p=argparse.ArgumentParser();p.add_argument('--bindgen',required=True,type=Path);p.add_argument('--native-profile',choices=['dev','pitfall-replay'],default='dev');a=p.parse_args()
env=os.environ.copy();target=Path(env.get('CARGO_TARGET_DIR',R/'target/cargo')).resolve();env['CARGO_TARGET_DIR']=str(target);env['CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS']='-C link-arg=--max-memory=67108864'
def run(args,log=None):
    if log:
        result=subprocess.run(list(map(str,args)),cwd=R,env=env,capture_output=True);(C/log).write_bytes(result.stdout+result.stderr);assert result.returncode==0,f'See {C/log}';return(result.stdout+result.stderr).decode(errors='replace')
    subprocess.run(list(map(str,args)),cwd=R,env=env,check=True)
assert subprocess.check_output([str(a.bindgen.resolve()),'--version']).decode().strip()=='wasm-bindgen 0.2.127'
run(['python',B/'verify-foundation.py']);run(['python',B/'verify-pins.py'])
profile=[] if a.native_profile=='dev' else ['--config','profile.pitfall-replay.inherits="dev"','--profile','pitfall-replay']
native=run(['cargo','+1.95.0','test','--workspace','--locked',*profile],'native-tests.log');native_count=sum(map(int,re.findall(r'test result: ok\. (\d+) passed;',native)));assert native_count==(14 if os.name=='nt' else 15),native_count
run(['python','-m','unittest','discover','-s','tests','-v'],'python-tests.log')
run(['cargo','+1.95.0','build','-p','pitfall-cli','--locked',*profile])
run(['python',B/'capture-original.py','--binary',target/('debug' if a.native_profile=='dev' else a.native_profile)/('pitfall.exe' if os.name=='nt' else 'pitfall')])
for extra in [[],['--lib','--target','wasm32-unknown-unknown']]:run(['cargo','+1.95.0','build','--manifest-path',B/'Cargo.toml','--locked','--release',*extra])
run(['python',B/'qualify-native.py'])
for binding,name in [('nodejs','node'),('web','web')]:
    run([a.bindgen.resolve(),target/'wasm32-unknown-unknown/release/pitfall_doctrine_workbench.wasm','--target',binding,'--out-dir',C/name]);(C/name/'package.json').write_text(json.dumps({'type':'commonjs'if binding=='nodejs'else'module'})+'\n',encoding='utf-8',newline='\n')
run(['node',B/'qualify-wasm.cjs'])
record=json.loads((C/'native-qualification.json').read_text(encoding='utf-8'));assert json.loads((C/'wasm-qualification.json').read_text(encoding='utf-8'))=={'cases':record['cases'],'failures':[]}
data=(C/'web/pitfall_doctrine_workbench_bg.wasm').read_bytes()
def leb(i):
    value=shift=0
    while True:
        byte=data[i];i+=1;value|=(byte&127)<<shift
        if not byte&128:return value,i
        shift+=7
i=8;mem=[]
while i<len(data):
    section=data[i];i+=1;size,i=leb(i);end=i+size
    if section==5:
        count,i=leb(i)
        for _ in range(count):
            flags,i=leb(i);minimum,i=leb(i);maximum,i=leb(i)if flags&1 else(None,i);mem.append((flags,minimum,maximum))
    i=end
assert len(mem)==1 and mem[0][0]==1 and mem[0][2]==1024,mem
record.update(status='Native/actual WASM core qualified; complete delivery evidence recorded separately',native_tests=native_count,original_native_tests=11,python_reference_tests=8,wasm_bytes=len(data),wasm_sha256=hashlib.sha256(data).hexdigest(),actual_memory_max_bytes=67108864,root_relocation='Only native report.root and human OK path become /workspace; all other native output bytes preserved')
(C/'core-qualification.json').write_text(json.dumps(record,indent=2)+'\n',encoding='utf-8',newline='\n');print(json.dumps(record))
