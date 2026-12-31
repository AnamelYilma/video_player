# Development Environment

This machine is prepared for parallel agent work on the Windows video and music player.

## Installed Versions

| Tool | Version | Notes |
|---|---|---|
| Git | `2.56.0.windows.4` | `C:\Program Files\Git\cmd\git.exe` |
| Microsoft C++ Build Tools | `17.14.47` (VS 2022) | `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools` |
| Windows SDK | `10.0.26100.0` | Installed with the C++ workload |
| Rust (`rustc`) | `1.101.0` (`4fe83d837 2026-12-22`) | Host/target: `x86_64-pc-windows-msvc` |
| Cargo | `1.101.0` (`6b5fa4792 2026-12-16`) | `rust-toolchain.toml` pins `channel = "stable"` with `rustfmt` and `clippy` |
| `rustfmt` | `1.12.0-stable` (`4fe83d837d 2026-12-22`) | Installed via `rustup` |
| `clippy` | `0.1.101` (`4fe83d837d 2026-12-22`) | Installed via `rustup` |
| `libmpv` | `mpv v0.42.0-321-g26d96d409` | Shared DLL + headers (`x86_64`, not `v3`) |
| Plain `mpv` | `mpv v0.42.0-321-g26d96d409` | Reference player (`x86_64`, same commit, for memory/CPU comparison) |
| FFmpeg | `9.0.2-essentials_build-www.gyan.dev` | Used only to generate small test media |
| `windows` crate | `0.101.0` | Win32, Direct2D, DirectWrite, Direct3D 11, DXGI, DirectComposition, LibraryLoader |

## libmpv Location and Licence

All downloaded native binaries live outside the repository so every agent shares one read-only copy:

- **libmpv DLL:** `%LOCALAPPDATA%\player-dev\mpv\libmpv-2.dll` (`99.4 MB` extracted; `28.54 MB` `.7z` archive)
- **libmpv headers:** `%LOCALAPPDATA%\player-dev\mpv\include\mpv\` (`client.h`, `render.h`, `render_gl.h`, `stream_cb.h`)
- **Plain mpv reference:** `%LOCALAPPDATA%\player-dev\mpv\reference\mpv.exe` / `mpv.com` (`33.07 MB` `.7z` archive)
- **Source:** `https://github.com/zhongfly/mpv-winbuild` (linked from `https://mpv.io/installation/`), release tag `2026-12-31-26d96d4092`
  - libmpv dev archive: `mpv-dev-lgpl-x86_64-20261231-git-26d96d4092.7z`
  - plain mpv archive: `mpv-x86_64-20261231-git-26d96d4092.7z`
- **Architecture:** standard `x86_64` (not `v3`), so the app also runs on older 64-bit Windows PCs.
- **Licence:** **LGPL** (`mpv-dev-lgpl` build) for `libmpv-2.dll` (linked dynamically at runtime; no import library needed). Plain reference `mpv` is the standard `x86_64` build used only for local benchmarking, not bundled with the app.

The Rust binary locates `libmpv-2.dll` via `%LOCALAPPDATA%\player-dev\mpv\libmpv-2.dll` using `LoadLibraryW` and `GetProcAddress`.

## Commands

Run from the repository root (`c:\workplace\coding\video_player`):

```powershell
# Check all required tools
.\scripts\check-env.ps1

# Build (debug)
cargo build

# Build (release: small, fast)
cargo build --release

# Run the libmpv smoke test app
cargo run -p app

# Run tests
cargo test

# Check formatting
cargo fmt --check

# Lint
cargo clippy
```
