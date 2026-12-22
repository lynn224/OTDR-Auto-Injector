#!/usr/bin/env bash
set -Eeuo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
cd "$ROOT"
mkdir -p artifacts
LOG="artifacts/ci_$(date -u +%Y%m%dT%H%M%SZ).log"
exec > >(tee "$LOG") 2>&1
echo "OTDR CI started: $(date -u -Is)"
status=0
run(){ echo; echo "+ $*"; "$@" || status=1; }
run cargo fmt --all -- --check
run cargo clippy --workspace --all-targets -- -D warnings
run cargo test --workspace
run cargo build --workspace --release
python - <<'PY' || status=1
import json,hashlib,pathlib,sys
p=pathlib.Path('fixtures/dataset_manifest.json'); m=json.loads(p.read_text())
for item in m['files']:
 f=pathlib.Path(item['path'])
 assert f.is_file(), f'Missing fixture: {f}'
 assert f.stat().st_size==item['size_bytes'], f'Size mismatch: {f}'
 assert hashlib.sha256(f.read_bytes()).hexdigest()==item['sha256'], f'Checksum mismatch: {f}'
print('Fixture manifest: PASS')
print('Dataset status:',m['dataset_status'])
print('Missing required fixtures:',len(m['missing_required_fixtures']))
PY
echo "CI_STATUS=$([[ $status -eq 0 ]] && echo PASS || echo FAIL)"
echo "CI_LOG=$LOG"
exit "$status"
