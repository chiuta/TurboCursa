**TURBOCURSA 1.23.0**: clean-room pseudo-3D arcade racer in Rust, native (minifb) and web (WASM), 8 languages, Apache-2.0.

- **Play in the browser:** download `turbocursa.html` and open it (a single self-contained file, no server needed), or install the web app from the presentation page.
- **Native:** `turbocursa-linux-x86_64.tar.gz` (plus `-glibc2.35` and `-glibc2.31` variants for older Linux), `turbocursa-windows-x86_64.zip`, `turbocursa-macos-arm64.tar.gz`, `turbocursa-macos-x86_64.tar.gz` (or `cargo run --release --features native,audio --bin turbo`).
- **Source:** `turbocursa-src.zip`. Every file is listed in `SHA256SUMS`; the one-line installers check it before they unpack anything.

What is new in 1.23.0: **Faleza** (`--faleza`, `?mode=faleza`), an endless courier run at sunset, with power-ups, a two-player duel and a saved top 5; grazing overtakes in Rush Hour; `turbocursa check-update`, which asks GitHub for a newer release only when you type it (it downloads nothing).

What was new in 1.22.1: an adversarial audit fixed mirrored Living Atlas tiles, NaN in the ear cue and stale licence text; 1.22.0 added a verified leaderboard replayed by CI, relay by letter, a voice co-driver (`?voice`), race by ear (`?ear`), a driving school (`--school`), the Descent (`--descent`), Partitura (`--melody`, `--midi`) and the Living Atlas (`--atlas`). See `CHANGELOG.md`.

Not verified on real hardware: sound output, touch devices, Safari/Firefox, the Windows and macOS binaries (built by CI, never run by the maintainer).
