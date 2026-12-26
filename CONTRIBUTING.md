# Contributing to TURBOCURSA

Thanks for helping. TURBOCURSA is a clean-room project: **all code and art must be original**.

## Ground rules

- **Clean-room.** Do not copy code, sprites, sounds, track data or ROM-derived material from other games or emulators (including Cannonball, whose core is non-commercial). Do not use third-party trademarks in code, UI or docs.
- **Licence.** Contributions are accepted under the Apache-2.0 licence of this repository.
- **Tests.** Run `./check.sh` (about 9 minutes) before opening a pull request; CI runs the same checks.
- **Languages.** UI strings exist in 8 languages (en, ro, fr, it, es, pt, de, hu). A new string needs all 8.
- **Published pages.** `docs/index.html` and `docs/turbocursa.html` carry a strict `script-src` (SHA-256 hashes of their inline scripts, no `'unsafe-inline'`). After editing either page (markup or script), run `python3 -I scripts/sync-version.py`: it refreshes the hashes and the build key at the end of the cache name in `docs/sw.js`; `./check.sh` fails if they are stale. The changed `sw.js` is what makes open pages offer "Update" (the `fff-upd` script at the end of each page; the new worker waits for that click).
- **Release asset.** `dist/turbocursa.html` is `web/index.template.html` with the WebAssembly module inlined, so its one inline script cannot be hashed in the template. The template's policy is `script-src 'wasm-unsafe-eval'` (never `'unsafe-inline'`); `./build_web.sh` computes the SHA-256 of that script on the final page, writes it into the CSP (`python3 -I scripts/sync-version.py --page dist/turbocursa.html`) and re-checks it with `--check`, so a stale or too-permissive policy stops the build instead of reaching the browser. `./check.sh` runs the same step on the template with a stand-in module (`--check-template`). Opened from `file://` the page needs no `'self'` (or any other origin) for scripts, because it loads no script file; checked in Chrome 158 (the page boots and races, no CSP violation). Only the document is requested there, the service worker is registered over http(s) only.
- **Icon.** Each page carries an inline `data:` SVG icon (`img-src` admits `data:`), so the browser never asks for `/favicon.ico` (that was a 404 in the console).
- **Dependencies.** Keep the web build dependency-free and the native build small; propose new crates in an issue first. Update `THIRD_PARTY_LICENSES.md` if dependencies change.

## Where help is most useful

1. **Playtesting**: play 15 minutes and file the "Playtest report" issue (pace, difficulty, anything boring, anything unfair).
2. **Sound**: listen on headphones and speakers and report levels or annoying sounds.
3. **Old Linux**: run the glibc 2.35 / 2.31 builds on real Ubuntu 20.04/22.04 or Debian 11 and report the result.
4. **Hand-made tracks**, **art** (portraits, vehicles), **translations review**.

Issues labelled `good first issue` are small and self-contained.
