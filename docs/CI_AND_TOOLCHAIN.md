# G0 — Dashboard verification

Added CI baseline (no release workflow). `.github/workflows/verify.yml` checks out Dashboard as dashboard/ and the public Editor repository as app/, pinned to bc15677a98bb1d9783a3b048314063c35d10f2f8, so ../app/cocos-shared resolves without a private token. Shared crate revision changes require deliberate review. Windows 2025 MSVC and Ubuntu 24.04 X11 jobs run locked tests and debug builds. Rust 1.100.1 is the version observed in the successful Editor Linux CI job; Dashboard/Windows compatibility must still be verified. Checkout pinned to commit; no persisted credentials, write permissions, tags or release publication. Linux uses explicit eframe/x11; existing Dashboard Cargo.lock may not cover it, so first probe may fail. Do not regenerate a lock silently or claim Linux support without actual test/build.

Local clone layout: see REPOS.md. Windows MSVC:
```powershell
rustup toolchain install 1.100.1-x86_64-pc-windows-msvc --profile minimal
cargo +1.100.1-x86_64-pc-windows-msvc test --locked
cargo +1.100.1-x86_64-pc-windows-msvc build --locked
```
For existing GNU setup, move the original dlltool workaround into machine-local CARGO_HOME/config.toml (merge, do not overwrite existing config):
```toml
[target.x86_64-pc-windows-gnu]
rustflags = ["-C", "dlltool=C:/your/mingw/bin/dlltool.exe"]
```
Use actual full MinGW binutils with assembler alongside dlltool. MSVC CI does not validate GNU. Linux local probe: install system OpenGL/X11 headers, run cargo +1.100.1 test --locked --features eframe/x11 and matching build. Do not mark target qualified from CI alone; screenshot/UI and Git/network workflows still need acceptance. D6.1 update tests included in workspace, D6.2 remains planned.

At creation: no Dashboard CI result yet, no local Cargo/Rustc. Inspect actual run logs and record results before claiming acceptance.

## UI smoke (2026-12-09)

2026-12-09 — G0/D0 UI smoke: previous Verify 47123389721 passed Windows MSVC and Linux X11 locked tests/debug build (Linux 8 tests, including all 5 D6.1 tests). Add screenshot-only Engines tab selector and skip Editor release listing in screenshot mode (startup Dashboard update already skipped). Linux CI installs Xvfb/xauth/Mesa software driver, runs the actual debug Dashboard twice with isolated APPDATA and 60s timeout, validates nonempty PNG signature and minimum dimensions for Projects and Engines. This is rendering smoke only; no click automation, visual assertions, live Git/network, install or real update acceptance. No local GUI/Cargo execution; new CI pending. Editor 3b2c376 Verify 48277056686 was still in progress at inspection; leave it uninterrupted. No shared pin change, dependency, tag or release.

Local Linux with Xvfb and software OpenGL: `xvfb-run -a ./target/debug/dashboard --screenshot /tmp/projects.png` and `xvfb-run -a ./target/debug/dashboard --screenshot /tmp/engines.png --screenshot-engines`. Set APPDATA to a fresh temporary directory for isolated settings. Both screenshot modes skip automatic network lookups; normal launch is unchanged. The CI check does not validate pixel content or user interactions.

## X11 runtime loader (2026-12-09)

2026-12-09 — G0/D0 X11 runtime dependency: Verify 48277582901 Windows passed; Linux 9 tests and locked build passed but actual render smoke failed in xkbcommon-dl (Library libxkbcommon-x11.so could not be loaded). Install libxkbcommon-x11-dev (runtime and unversioned loader name) and preflight dlopen via Python ctypes before build. Keep both real render probes required. No application/source or lockfile change. New CI pending; no local GUI execution; UI interaction acceptance remains pending. Editor 3b2c376 Verify 48277056686 now passed both Chromium gates. No release/tag.

Ubuntu: install `libxkbcommon-x11-dev` alongside existing X11/OpenGL packages. The CI preflight checks `ctypes.CDLL("libxkbcommon-x11.so")`; the render smoke remains the actual runtime gate.
