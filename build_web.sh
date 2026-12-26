#!/usr/bin/env bash
# Needs: rustup target add wasm32-unknown-unknown  (opt-level 3 + wasm SIMD: about twice as fast as -Os)
set -euo pipefail
RUSTFLAGS="-C opt-level=3 -C target-feature=+simd128" cargo build --release --target wasm32-unknown-unknown
mkdir -p dist
# base64 is done in python (portable: no GNU `base64 -w0`, no huge argv)
python3 - <<'PY'
import base64
wasm = open("target/wasm32-unknown-unknown/release/turbocursa.wasm", "rb").read()
import re
ver = re.search(r'^version\s*=\s*"([^"]+)"', open("Cargo.toml", encoding="utf-8").read(), re.M).group(1)
# UTF-8 both ways: the CSP hash below is the SHA-256 of the script's UTF-8 text, which must be what the browser decodes
t = open("web/index.template.html", encoding="utf-8").read().replace("__WASM_B64__", base64.b64encode(wasm).decode()).replace("__VERSION__", ver)
open("dist/turbocursa.html", "w", encoding="utf-8").write(t)
print("dist/turbocursa.html ready (%d bytes)" % len(t))
PY
# Content-Security-Policy of the release asset: `script-src 'wasm-unsafe-eval' 'sha256-…'`, no 'unsafe-inline'. The wasm lives INSIDE the
# page's one inline script, so the SHA-256 of that script exists only on this final page (the template cannot carry it): it is computed
# here and written into the CSP meta, and a policy that is stale or still allows 'unsafe-inline' fails the build instead of the browser.
# Opened from file:// the page needs no 'self' (or any other origin) in script-src, because it loads no script file; a hash-listed inline
# script runs the same from file:// and from https:// (checked in Chrome 158, see CONTRIBUTING.md).
python3 -I scripts/sync-version.py --page dist/turbocursa.html
python3 -I scripts/sync-version.py --page dist/turbocursa.html --check
cp web/pwa/* dist/
# the worker's cache name ends in a hash of the page: a republished build changes sw.js, and open pages offer "Update"
python3 -I scripts/sync-version.py --stamp dist/sw.js dist/turbocursa.html
echo "PWA files copied to dist/"
