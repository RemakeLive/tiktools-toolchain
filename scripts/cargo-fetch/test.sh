#!/usr/bin/env bash
set -euo pipefail
fixture="$(mktemp -d)"
shim="$fixture/shim"
trap 'unlink "$fixture/git"; unlink "$shim"; rmdir "$fixture"' EXIT
rustc --edition 2021 -Dwarnings "$(dirname "$0")/git.rs" -o "$shim"
cat > "$fixture/git" <<'MOCK'
#!/usr/bin/env bash
if [[ ${FAIL_SHALLOW:-0} == 1 && " $* " == *" --depth=1 "* ]]; then
  exit 1
fi
printf '%s\n' "$@"
MOCK
chmod +x "$fixture/git"
export TOOLCHAIN_REAL_GIT="$fixture/git"

check() {
  local expected="$1"
  shift
  local actual
  actual="$("$shim" "$@")"
  if [[ "$actual" != "$expected" ]]; then
    diff -u <(printf '%s\n' "$expected") <(printf '%s\n' "$actual")
    return 1
  fi
}

revision=3e9236361fa97a9e6c685f4833ac457ae2d8c50a
ref="+$revision:refs/commit/$revision"
url=https://github.com/microsoft/TypeScript.git
check "$(printf '%s\n' -c core.fsmonitor=false fetch --depth=1 --no-tags "$url" "$ref")" \
  -c core.fsmonitor=false fetch --no-tags "$url" "$ref"
check "$(printf '%s\n' fetch --no-tags "$url" refs/heads/main)" \
  fetch --no-tags "$url" refs/heads/main
check "$(printf '%s\n' fetch --no-tags https://example.com/repo "$ref")" \
  fetch --no-tags https://example.com/repo "$ref"
check "$(printf '%s\n' remote add origin "$url")" remote add origin "$url"
check "$(printf '%s\n' fetch "$url" "+$revision:refs/commit/${revision/a/b}")" \
  fetch "$url" "+$revision:refs/commit/${revision/a/b}"

FAIL_SHALLOW=1 check "$(printf '%s\n' fetch --no-tags "$url" "$ref")" \
  fetch --no-tags "$url" "$ref"

# Cargo can resolve Oxc directly from Cargo.lock or through the Vize gitlink.
for remote in https://github.com/oxc-project/oxc https://github.com/oxc-project/oxc.git; do
  check "$(printf '%s\n' fetch --depth=1 --no-tags "$remote" "$ref")" \
    fetch --no-tags "$remote" "$ref"
done
