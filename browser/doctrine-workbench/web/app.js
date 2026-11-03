const $=id=>document.getElementById(id), enc=new TextEncoder();
const state={files:[],original:null,label:'Supplied workspace',selected:null,next:1,version:0,read:0,reading:false,worker:null,generation:0,ready:false,task:null,job:0,startTimer:null,taskTimer:null,available:[],opened:null,pending:null,report:null};
const limits={files:128,file:131072,total:524288,request:4194304,startup:10000,compute:8000,read:5000};
const decode=bytes=>new TextDecoder('utf-8',{fatal:true,ignoreBOM:true}).decode(bytes);
const clone=files=>files.map(f=>({...f,bytes:new Uint8Array(f.bytes)}));
const selected=()=>state.files.find(f=>f.id===state.selected);
const originalFile=()=>state.original?.files.find(f=>f.id===state.selected);
const record=f=>({id:String(state.next++),path:f.path,bytes:new Uint8Array(f.bytes)});
function request(files=state.files,label=state.label){return {label,files:files.map(f=>({path:f.path,bytes:Array.from(f.bytes)}))};}
function download(name,data,type='application/octet-stream'){const url=URL.createObjectURL(new Blob([data],{type}));const a=document.createElement('a');a.href=url;a.download=name;a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);}
function basename(path){return path.split('/').at(-1)||'file.bin';}
function buttons(){ $('check').disabled=!state.ready||!!state.task;$('cancel').disabled=!state.task;$('apply-manifest').disabled=!state.ready||!!state.task||state.reading||!state.opened;$('load-files').disabled=state.reading||!state.available.length; }
function clearResult(message='Source changed; check the current supplied files.'){
  state.report=null;$('findings').hidden=true;$('result-status').textContent=message;$('raw').textContent='';$('human').textContent='';$('metrics').textContent='';
  for(const id of ['save-json','save-human','save-report'])$(id).disabled=true;
  for(const id of ['finding-rows','registry-rows','entry-rows'])$(id).replaceChildren();
}
function clearJob(){clearTimeout(state.taskTimer);state.task=null;state.job++;buttons();}
function dispose(){clearTimeout(state.startTimer);clearJob();state.worker?.terminate();state.worker=null;state.ready=false;buttons();}
function fail(message){dispose();clearResult(message);$('engine-status').textContent=message;$('task-status').textContent=message;}
function boot(){
  dispose();clearResult('Engine restarting; supplied source retained.');$('engine-status').textContent='Loading Rust engine…';
  const generation=++state.generation, started=performance.now();let worker;
  try{worker=new Worker(new URL('./worker.js',import.meta.url),{type:'module'});}catch{fail('Worker unavailable; source and downloads remain usable.');return;}
  state.worker=worker;
  state.startTimer=setTimeout(()=>{if(generation===state.generation)fail('Rust startup deadline exceeded; source retained. Restart or use downloads.');},limits.startup);
  worker.onerror=()=>{if(generation===state.generation&&state.worker===worker)fail('Rust worker unavailable; source retained.');};
  worker.onmessage=({data})=>{
    if(generation!==state.generation||state.worker!==worker)return;
    if(data.kind==='ready'){clearTimeout(state.startTimer);state.ready=true;$('engine-status').textContent='Rust engine ready';$('metrics').textContent=`Worker startup ${(performance.now()-started).toFixed(1)} ms.`;buttons();return;}
    if(data.kind==='startup-error'){fail(data.message);return;}
    const task=state.task;if(!task||data.id!==task.id)return;
    clearJob();
    if(task.version!==state.version||(task.mode==='import'&&task.read!==state.read)){$('task-status').textContent='Discarded stale result; source retained.';return;}
    if(data.kind==='worker-error'){fail(data.message);return;}
    if(data.kind!=='result'){fail('Unexpected worker response; source retained.');return;}
    if(task.mode==='import')finishManifest(task,data.result,data.compute_ms);else show(data.result,data.compute_ms);
  };
}
function dirty(message){const busy=!!state.task;state.version++;state.read++;clearJob();clearResult();$('task-status').textContent=message||'Source changed; run a new check.';if(busy)boot();}
function beginRead(){state.read++;const busy=!!state.task;clearJob();clearResult('Input read pending; current source retained.');$('task-status').textContent='Reading input; no new native check result.';if(busy)boot();state.reading=state.read;buttons();return state.read;}
function finishRead(token){if(state.reading===token){state.reading=false;if(!state.task&&!state.report&&$('result-status').textContent==='Input read pending; current source retained.'){$('result-status').textContent='Input was not applied; current workspace retained.';$('task-status').textContent='No new native check result.';}}buttons();}
async function deadline(promise){let timer;try{return await Promise.race([promise,new Promise((_,reject)=>timer=setTimeout(()=>reject(new Error('Read deadline exceeded; previous workspace retained.')),limits.read))]);}finally{clearTimeout(timer);}}
function shapeResourceError(data){
  if(!data||typeof data.label!=='string'||!Array.isArray(data.files))return 'Workspace must contain label and files.';
  if(enc.encode(data.label).length>256)return 'Workspace label exceeds 256 UTF-8 bytes; opened JSON remains downloadable.';
  if(data.files.length>limits.files)return 'Editor limit: 128 supplied files; opened JSON remains downloadable.';
  let total=0;
  for(const f of data.files){if(typeof f.path!=='string'||!Array.isArray(f.bytes)||f.bytes.some(b=>!Number.isInteger(b)||b<0||b>255))return 'Invalid path or byte array.';if(f.bytes.length>limits.file)return 'Editor file limit: 128 KiB; opened JSON remains downloadable.';total+=f.bytes.length;}
  return total>limits.total?'Editor tree limit: 512 KiB; opened JSON remains downloadable.':null;
}
function setWorkspace(data,{original=false,kind='example'}={}){
  dirty();state.files=data.files.map(record);state.label=data.label;state.selected=state.files[0]?.id??null;
  if(original||!state.original){state.original={label:state.label,files:clone(state.files),kind};}
  $('workspace-label').value=state.label;renderFiles();$('source-status').textContent=`${state.label} · ${state.files.length} supplied files; host filesystem not inspected.`;
}
function renderFiles(){
  const menu=$('file-slot');menu.replaceChildren();
  for(const [index,file] of state.files.entries()){const option=document.createElement('option');option.value=file.id;option.textContent=`${index+1}. ${file.path}`;menu.append(option);}
  if(!selected())state.selected=state.files[0]?.id??null;menu.value=state.selected??'';menu.disabled=!state.files.length;
  $('restore-workspace').disabled=!state.original;$('save-original-workspace').disabled=!state.original;
  $('original-summary').textContent=state.original?`Original snapshot: ${state.original.label} · ${state.original.files.length} files.`:'No original snapshot.';
  renderEditor();
}
function updateNames(){for(const [index,file]of state.files.entries()){$('file-slot').options[index].textContent=`${index+1}. ${file.path}`;}}
function renderEditor(){
  const file=selected(),old=originalFile();$('file-path').disabled=!file;$('remove-file').disabled=!file;$('save-current-file').disabled=!file;
  $('restore-file').disabled=!old;$('save-original-file').disabled=!old;$('replace-text').hidden=true;
  $('file-path').value=file?.path??'';$('document').value='';$('document').disabled=!file;
  if(!file){$('file-note').textContent='Select or add a supplied file.';return;}
  try{$('document').value=decode(file.bytes);$('document').disabled=false;$('file-note').textContent=`${file.bytes.length} exact current bytes. Current bytes stay exact until you edit; original snapshot retained.`;}
  catch{$('document').disabled=true;$('replace-text').hidden=false;$('file-note').textContent=`${file.bytes.length} opaque bytes: invalid UTF-8. Retained for native read diagnostics and byte download; no text was silently substituted.`;}
}
function startTask(mode,text,candidate=null){
  if(!state.ready||state.task)return;
  clearResult('Checking supplied files…');const task={id:++state.job,version:state.version,read:state.read,mode,candidate};state.task=task;buttons();
  $('task-status').textContent=mode==='import'?'Rust is checking the opened workspace JSON…':'Rust is checking the supplied files…';
  state.worker.postMessage({id:task.id,request:text});
  state.taskTimer=setTimeout(()=>{if(state.task?.id===task.id)fail('Computation deadline exceeded; source retained. Restart to try again.');},limits.compute);
}
function check(){
  const oversized=state.files.some(f=>f.bytes.length>limits.file),total=state.files.reduce((n,f)=>n+f.bytes.length,0);
  if(oversized||total>limits.total||state.files.length>limits.files||enc.encode(state.label).length>256){clearResult('Browser input budget exceeded; current bytes retained. Reduce the supplied selection or use the native CLI.');return;}
  const text=JSON.stringify(request());if(enc.encode(text).length>limits.request){clearResult('Request limit: 4 MiB; source retained.');return;}startTask('check',text);
}
function cell(row,text){const td=document.createElement('td');td.textContent=text;row.append(td);return td;}
function openSourceButton(path){
  const target=state.files.find(f=>f.path===path)??state.files.find(f=>f.path==='.pitfall/PITFALL.md');const button=document.createElement('button');
  button.textContent=target?(target.path===path?'Open file':'Open index'):'Not supplied';button.disabled=!target;
  button.onclick=()=>{state.selected=target.id;$('file-slot').value=target.id;renderEditor();$('file-path').focus();};return button;
}
function labelCells(id,labels){for(const row of $(id).rows)for(const [i,td]of Array.from(row.cells).entries())td.dataset.label=td.colSpan>1?'Result':labels[i];}
function show(result,ms){
  clearResult();
  if(result?.kind==='refusal'){$('result-status').textContent=`Admission refused · ${result.code}: ${result.message}`;$('task-status').textContent='No partial native result exported. Current source remains downloadable.';return;}
  try{
    if(result?.kind!=='report'||typeof result.native_json_stdout!=='string'||typeof result.native_human_stdout!=='string')throw Error('shape');
    const reports=JSON.parse(result.native_json_stdout),report=reports[0];if(reports.length!==1||!Array.isArray(report.entries)||!Array.isArray(report.findings)||!Array.isArray(report.registry))throw Error('shape');
    state.report=result;$('raw').textContent=result.native_json_stdout;$('human').textContent=result.native_human_stdout;
    $('result-status').textContent=`Errors: ${result.errors} · warnings: ${result.warnings} · native exit ${result.native_exit} · supplied files only`;
    $('task-status').textContent='Structural check complete. Statuses/evidence remain owner declarations.';$('findings').hidden=false;
    for(const finding of report.findings){const row=document.createElement('tr');cell(row,`${finding.severity} / ${finding.code}`);cell(row,`${finding.path}${finding.entry_id?' · '+finding.entry_id:''}`);cell(row,finding.message);cell(row,'').append(openSourceButton(finding.path));$('finding-rows').append(row);}
    if(!report.findings.length){const row=document.createElement('tr');const td=cell(row,'No native findings. This is not proof of doctrine, evidence or review.');td.colSpan=4;$('finding-rows').append(row);}
    for(const item of report.registry){const row=document.createElement('tr');cell(row,`${item.namespace} / ${item.kind}`);cell(row,item.path);cell(row,item.owner);$('registry-rows').append(row);}
    for(const entry of report.entries){const row=document.createElement('tr');const source=cell(row,`${entry.namespace} / ${entry.id} / ${entry.path}`);source.append(document.createElement('br'),openSourceButton(entry.path));cell(row,`${entry.title} · ${entry.kind} / ${entry.format}`);cell(row,`Raw: ${entry.status_raw??'(absent)'}\nTyped: ${entry.status??'unmapped / absent'}\nSupplied declaration`);const pre=document.createElement('pre');pre.textContent=JSON.stringify(entry.fields,null,2);cell(row,'').append(pre);$('entry-rows').append(row);}
    labelCells('finding-rows',['Severity / code','Path / entry','Message','Source']);labelCells('registry-rows',['Namespace / type','Path','Declared owner']);labelCells('entry-rows',['Namespace / ID / file','Title / type','Raw and typed status','Fields']);
    for(const id of ['save-json','save-human','save-report'])$(id).disabled=false;
    $('metrics').textContent=`${state.files.length} supplied files · ${state.files.reduce((n,f)=>n+f.bytes.length,0).toLocaleString()} bytes · Rust computation ${Number(ms).toFixed(1)} ms. Observation, not a performance guarantee.`;
  }catch{fail('Malformed Rust response; source retained. Restart to try again.');}
}
async function loadExample(){
  const token=beginRead(),name=$('example').value;
  try{const response=await deadline(fetch(`examples/${name}.json`));if(!response.ok)throw Error('Example unavailable; previous workspace retained.');const bytes=await deadline(response.arrayBuffer());if(bytes.byteLength>limits.request)throw Error('Example exceeds request budget.');const data=JSON.parse(decode(bytes));const error=shapeResourceError(data);if(error)throw Error(error);if(token!==state.read)return;setWorkspace(data);$('import-status').textContent='Example loaded. Any original imported snapshot remains independently downloadable.';}
  catch(error){if(token===state.read)$('source-status').textContent=error.message;}
  finally{finishRead(token);}
}
function selectionFrom(files,folder){
  state.read++;state.available=[];$('import-selection').replaceChildren();
  if(files.length>1000){$('selection-note').textContent='Selection exceeds 1000 file handles; nothing loaded. Choose a smaller folder or individual doctrine files.';buttons();return;}
  const root=folder?files[0]?.webkitRelativePath.split('/')[0]:null;
  if(folder&&files.some(file=>!root||!file.webkitRelativePath.startsWith(root+'/'))){$('selection-note').textContent='Folder paths unavailable or inconsistent; use individual files and explicit relative paths. Nothing loaded.';buttons();return;}
  for(const file of files){const relative=folder?file.webkitRelativePath.slice(root.length+1):file.name;state.available.push({file,path:relative,chosen:/\.md$/i.test(relative)});}
  for(const item of state.available){const row=document.createElement('div');row.className='selection-row';const box=document.createElement('input');box.type='checkbox';box.checked=item.chosen;box.setAttribute('aria-label',`Select ${item.path}`);box.onchange=()=>{item.chosen=box.checked;state.read++;};const path=document.createElement('input');path.value=item.path;path.setAttribute('aria-label',`Relative path for ${item.file.name}`);path.oninput=()=>{item.path=path.value;state.read++;};const size=document.createElement('span');size.textContent=`${item.file.size} bytes`;row.append(box,path,size);$('import-selection').append(row);}
  $('selection-note').textContent=`${state.available.length} available files${folder?' beneath selected root '+root:''}. Markdown initially selected; review paths and selection. Unselected files are not checked.`;buttons();
}
async function loadSelected(){
  const chosen=state.available.filter(f=>f.chosen);
  if(chosen.length>limits.files||chosen.some(x=>x.file.size>limits.file)||chosen.reduce((n,x)=>n+x.file.size,0)>limits.total){$('import-status').textContent='Selection exceeds 128 files, 128 KiB/file or 512 KiB total. No bytes loaded; previous workspace retained.';return;}
  const token=beginRead();$('import-status').textContent='Reading selected bytes…';
  try{const files=await deadline(Promise.all(chosen.map(async item=>({path:item.path,bytes:Array.from(new Uint8Array(await item.file.arrayBuffer()))}))));if(token!==state.read)return;const error=shapeResourceError({label:'Imported selected files',files});if(error)throw Error(error);setWorkspace({label:'Imported selected files',files},{original:true,kind:'import'});$('import-status').textContent=`Loaded ${files.length} selected files. Invalid UTF-8 bytes remain intact for native checks.`;}
  catch(error){if(token===state.read)$('import-status').textContent=error.message;}
  finally{finishRead(token);}
}
async function readManifest(file){
  state.opened=file;state.pending=null;$('save-opened-manifest').disabled=false;const token=beginRead();$('import-status').textContent=`Reading ${file.name}…`;
  try{if(file.size>limits.request)throw Error('Workspace JSON exceeds 4 MiB; original bytes remain downloadable.');const bytes=await deadline(file.arrayBuffer());const text=decode(bytes);if(token!==state.read)return;state.pending={text,parsed:null};$('import-status').textContent='JSON bytes retained. Import with Rust to validate shape; no unknown fields will be dropped.';}
  catch(error){if(token===state.read)$('import-status').textContent=error.message;}
  finally{finishRead(token);}
}
async function applyManifest(){
  if(!state.pending){if(state.opened)await readManifest(state.opened);return;}
  let parsed;try{parsed=JSON.parse(state.pending.text);}catch{$('import-status').textContent='Malformed JSON; current workspace retained and opened bytes downloadable.';return;}
  startTask('import',state.pending.text,{text:state.pending.text,parsed});
}
function finishManifest(task,result,ms){
  if(!result||!['report','refusal'].includes(result.kind)){fail('Malformed import response; current source retained.');return;}
  if(result?.kind==='refusal'&&['RequestShape','RequestLimit'].includes(result.code)){$('import-status').textContent=`Import refused: ${result.message}. Current workspace retained; opened JSON bytes downloadable.`;show(result,ms);return;}
  const error=shapeResourceError(task.candidate.parsed);if(error){$('import-status').textContent=error;clearResult('Import not applied; current workspace retained.');return;}
  setWorkspace(task.candidate.parsed,{original:true,kind:'import'});$('import-status').textContent='Workspace imported without source-field coercion; original JSON bytes remain separate.';show(result,ms);
}
$('file-slot').onchange=()=>{state.selected=$('file-slot').value;renderEditor();};
$('workspace-label').oninput=()=>{state.label=$('workspace-label').value;dirty();};
$('file-path').oninput=()=>{const f=selected();if(f){f.path=$('file-path').value;dirty();updateNames();}};
$('document').oninput=()=>{const f=selected();if(f){f.bytes=enc.encode($('document').value);dirty();$('file-note').textContent=`${f.bytes.length} current UTF-8 bytes; original snapshot unchanged.`;}};
$('add-file').onclick=()=>{const f={id:String(state.next++),path:$('new-path').value||'new.md',bytes:new Uint8Array()};state.files.push(f);state.selected=f.id;dirty();renderFiles();};
$('remove-file').onclick=()=>{state.files=state.files.filter(f=>f.id!==state.selected);state.selected=null;dirty();renderFiles();};
$('replace-text').onclick=()=>{const f=selected();if(f){f.bytes=new Uint8Array();dirty();renderEditor();$('document').focus();}};
$('restore-file').onclick=()=>{const old=originalFile(),f=selected();if(old&&f){f.path=old.path;f.bytes=new Uint8Array(old.bytes);dirty();renderFiles();}};
$('restore-workspace').onclick=()=>{if(state.original){dirty();state.files=clone(state.original.files);state.label=state.original.label;state.selected=state.files[0]?.id??null;$('workspace-label').value=state.label;renderFiles();$('source-status').textContent='Original workspace bytes and paths restored.';}};
$('check').onclick=check;$('restart').onclick=boot;$('cancel').onclick=()=>{dispose();$('task-status').textContent='Cancelled; source retained.';boot();};
$('load-example').onclick=loadExample;
$('files-input').onchange=()=>{selectionFrom(Array.from($('files-input').files),false);$('files-input').value='';};
$('folder-input').onchange=()=>{selectionFrom(Array.from($('folder-input').files),true);$('folder-input').value='';};
$('load-files').onclick=loadSelected;
$('manifest-input').onchange=()=>{const f=$('manifest-input').files[0];if(f)readManifest(f);$('manifest-input').value='';};
$('apply-manifest').onclick=applyManifest;
$('save-opened-manifest').onclick=()=>{if(state.opened)download(state.opened.name,state.opened);};
$('save-original-workspace').onclick=()=>{if(state.original)download('pitfall-original-workspace.json',JSON.stringify(request(state.original.files,state.original.label),null,2)+'\n','application/json');};
$('save-current-workspace').onclick=()=>download('pitfall-current-workspace.json',JSON.stringify(request(),null,2)+'\n','application/json');
$('save-original-file').onclick=()=>{const f=originalFile();if(f)download(basename(f.path),f.bytes);};
$('save-current-file').onclick=()=>{const f=selected();if(f)download(basename(f.path),f.bytes);};
$('save-json').onclick=()=>{if(state.report)download('pitfall-native-stdout.json',state.report.native_json_stdout,'application/json');};
$('save-human').onclick=()=>{if(state.report)download('pitfall-native-stdout.txt',state.report.native_human_stdout,'text/plain;charset=utf-8');};
$('save-report').onclick=()=>{if(state.report)download('pitfall-workbench-report.json',JSON.stringify(state.report,null,2)+'\n','application/json');};
boot();loadExample();
