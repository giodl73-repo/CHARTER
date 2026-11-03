"""Reverse only the reviewed IO seam, protecting all original parser/rule bodies."""
import hashlib,json,re
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1];record=json.loads((B/'native-foundation.json').read_text(encoding='utf-8'))
def original_core(text):
    for line in ['pub mod portable;\n','mod source;\n']:
        assert text.count(line)==1;text=text.replace(line,'',1)
    text=text.removeprefix('\n').replace('#[cfg(test)]\nuse std::fs;','use std::fs;',1)
    start=text.index('pub fn validate_repository(');body=text.index('\nfn validate_source(',start)
    wrapper=text[start:body]
    expected='pub fn validate_repository(root: &Path) -> ValidationReport { let root = root.canonicalize().unwrap_or_else(|_| absolute_path(root)); validate_source(root, &source::NativeFilesystem) }'
    assert re.sub(r'\s','',wrapper)==re.sub(r'\s','',expected),'native wrapper drift'
    end=text.index('{',body)+2
    signature=text[body:end];assert re.sub(r'\s','',signature)=='fnvalidate_source(root:PathBuf,source:&implsource::RepositorySource)->ValidationReport{'
    prefix='pub fn validate_repository(root: &Path) -> ValidationReport {\n    let root = root.canonicalize().unwrap_or_else(|_| absolute_path(root));\n'
    text=text[:start]+prefix+text[end:]
    for old,new in [('!source.is_file(&index)','!index.is_file()'),('!source.is_file(&joined)','!joined.is_file()'),('source.read_text(&index)','fs::read_to_string(&index)'),('source.read_text(&joined)','fs::read_to_string(&joined)'),('source.resolve(&root, &index, &raw.path)','contained_path(&root, &index, &raw.path)')]:
        assert text.count(old)==1,(old,text.count(old));text=text.replace(old,new,1)
    start=text.index('fn lexical_contained_path(');body=text.index('{\n',start)+2;end=text.index('\nfn contained_path(',body)
    lexical=text[body:end];assert lexical.endswith('    Some(path)\n}\n');lexical=lexical.removesuffix('    Some(path)\n}\n')
    native_body=text.index('{\n',end)+2
    text=text[:start]+text[end+1:native_body]+text[native_body:].replace('    let path = lexical_contained_path(root, index, raw)?;\n',lexical,1)
    return text
for row in record['files']:
    if row['path'] in record['mutable_docs']:continue
    data=(R/row['path']).read_bytes().replace(b'\r\n',b'\n')
    if row['path'] in record['body_preserved_files']:data=original_core(data.decode()).encode()
    assert hashlib.sha256(data).hexdigest()==row['normalized_sha256'],row['path']
assert hashlib.sha256((B/'original-cli-controls.json').read_bytes()).hexdigest()==record['frozen_cli_sha256']
print('47 original bodies + mechanically restored native core protected; 2 mutable entry docs; raw frozen62 unchanged')
