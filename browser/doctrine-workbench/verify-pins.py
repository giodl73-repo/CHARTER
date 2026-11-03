import tomllib
from pathlib import Path
B=Path(__file__).resolve().parent;R=B.parents[1]
def packages(path):
    return {(p['name'],p['version'],p.get('source'),p.get('checksum')) for p in tomllib.loads(path.read_text(encoding='utf-8'))['package'] if p.get('source')}
original=packages(R/'Cargo.lock');adapter=packages(B/'Cargo.lock');assert original<=adapter,original-adapter
print('Original registry versions/checksums retained:',len(original))
