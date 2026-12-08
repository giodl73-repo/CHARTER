const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict');
const c=path.join(__dirname,'.cache');const wasm=require(path.join(c,'node/pitfall_doctrine_workbench.js'));
const rows=JSON.parse(fs.readFileSync(path.join(c,'native-controls.json'),'utf8'));
for(const row of rows)assert.equal(wasm.check(row.request),row.response,row.label);
fs.writeFileSync(path.join(c,'wasm-qualification.json'),JSON.stringify({cases:rows.length,failures:[]},null,2)+'\n');console.log('Actual WASM outcomes:',rows.length);
