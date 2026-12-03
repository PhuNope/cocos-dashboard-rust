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
