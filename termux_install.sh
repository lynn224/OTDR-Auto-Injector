#!/data/data/com.termux/files/usr/bin/bash
set -Eeuo pipefail
BASE="${HOME}/otdr_auto_injector_v3"
REPO_NAME="${OTDR_REPO_NAME:-OTDR-Auto-Injector}"
BRANCH="main"
mkdir -p "$BASE"
# Extracted package root is the script's directory; copy source into a clean working tree.
SRC="$(cd "$(dirname "$0")" && pwd)"
if [[ "$SRC" != "$BASE" ]]; then
  mkdir -p "$BASE"
  tar -C "$SRC" --exclude='./.git' -cf - . | tar -C "$BASE" -xf -
fi
cd "$BASE"
command -v pkg >/dev/null || { echo 'Jalankan dari Termux.'; exit 1; }
pkg update -y
pkg install -y git gh openssh curl jq python unzip coreutils
if ! gh auth status >/dev/null 2>&1; then
  echo 'Masukkan GitHub PAT secara tersembunyi. Token tidak disimpan ke file.'
  read -r -s -p 'GitHub PAT: ' TOKEN; echo
  [[ -n "$TOKEN" ]] || { echo 'PAT kosong.'; exit 1; }
  export GH_TOKEN="$TOKEN"; unset TOKEN
fi
gh auth status >/dev/null
OWNER="$(gh api user --jq .login)"
FULL="$OWNER/$REPO_NAME"
if gh repo view "$FULL" >/dev/null 2>&1; then
  echo "Repository $FULL sudah ada; untuk menghindari overwrite, hentikan."
  echo 'Gunakan nama repository baru dengan OTDR_REPO_NAME=... lalu jalankan ulang.'; exit 2
fi
# Repository creation needs fine-grained PAT Repository creation: write (or Administration: write).
gh api --method POST /user/repos -f name="$REPO_NAME" -F private=true -f description='OTDR Auto Injector Rust core and automated CI' >/dev/null
git init -b "$BRANCH"
git config user.name "OTDR Bootstrap"
git config user.email "otdr-bootstrap@users.noreply.github.com"
git add -A
git commit -m 'Bootstrap OTDR Auto Injector workspace and fixtures'
git remote add origin "https://github.com/$FULL.git"
git push -u origin "$BRANCH"
# Codespaces permission required: Codespaces write on this repository.
CS="$(gh codespace create --repo "$FULL" --branch "$BRANCH" --idle-timeout 10m --retention-period 1d --display-name 'OTDR-Auto-CI' --json name -q .name)"
echo "Codespace: $CS"
cleanup(){ gh codespace stop -c "$CS" >/dev/null 2>&1 || true; unset GH_TOKEN; }
trap cleanup EXIT
# Wait until SSH is ready, then execute CI and copy logs back.
for i in $(seq 1 30); do
  if gh codespace ssh -c "$CS" -- 'echo READY' >/dev/null 2>&1; then break; fi
  sleep 10
done
mkdir -p "$BASE/results"
set +e
gh codespace ssh -c "$CS" -- 'cd /workspaces/OTDR-Auto-Injector && bash scripts/ci/run_all.sh'
CI_RC=$?
set -e
gh codespace cp -c "$CS" "/workspaces/$REPO_NAME/artifacts" "$BASE/results/" >/dev/null 2>&1 || true
echo "Repository: https://github.com/$FULL"
echo "CI exit code: $CI_RC"
echo "Logs (if copy succeeded): $BASE/results/artifacts"
exit "$CI_RC"
