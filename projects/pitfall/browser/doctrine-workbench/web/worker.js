import init,{check} from './pkg/pitfall_doctrine_workbench.js';
let ready=false;
try{await init();ready=true;postMessage({kind:'ready'});}catch{postMessage({kind:'startup-error',message:'WASM could not start. Source and downloads remain available.'});}
onmessage=({data})=>{if(!ready)return;try{const start=performance.now();const result=JSON.parse(check(data.request));postMessage({kind:'result',id:data.id,result,compute_ms:performance.now()-start});}catch{postMessage({kind:'worker-error',id:data.id,message:'Rust worker failed; source retained. Restart to try again.'});}};
