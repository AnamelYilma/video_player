# Video & Music Player (Windows)

A small, fast, minimalist native Windows video and music player built with Rust, Win32, Direct2D/DirectWrite, and dynamically loaded `libmpv-2.dll`.

## Highlights

- **Tiny binary:** release executable stays well under 10 MB (only `windows` crate dependency; no webview, no JS runtime, no telemetry).
- **Quiet interface:** only the video is on screen until the pointer moves. Overlay window is hidden (`SW_HIDE`) when idle.
- **Speed tools:** `C` (+0.5× up to 4.0×), `X` (−0.5× down to 0.5×), `Z` (toggle 1.0× ↔ last speed), hold `Alt` (temporary speed like YouTube, safe with `Alt+Tab`/`Alt+F4`), pitch-corrected natural voices.
- **Pop-up mode (`P`):** borderless video corner-to-corner, aspect-ratio locked resize, drag anywhere to move, cycles *On top while playing* → *Always on top* → *Never on top*.
- **Playlists (`L`):** Now playing + Auto series grouping + custom editable playlists, natural episode order, hover quick view, lazy 208×117 cached thumbnails released when panel closes.
- **Audio & subtitles:** remember preferred audio language, cycle audio (`A`) / subtitles (`S`), non-blocking one-shot sidecar subtitle scan, external subtitle picker.
- **Video light (`B`):** brighten dark films (100%–200%) without dimming/changing the rest of the screen.
- **Languages:** English and Amharic (`DESIGN.md` §13), follows Windows UI language.
- **Crash-safe storage:** atomic writes in `%LOCALAPPDATA%\video-player\`.

## Build & Run

```powershell
.\scripts\check-env.ps1
cargo build --release
.\target\release\video-player.exe [path-to-file-or-folder]
```

## Test & Benchmark

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
powershell -ExecutionPolicy Bypass -File .\tools\make-test-media.ps1
powershell -ExecutionPolicy Bypass -File .\tools\bench.ps1
```

## Runtime Dependency

Requires `libmpv-2.dll` (LGPL) either beside `video-player.exe` or at `%LOCALAPPDATA%\player-dev\mpv\libmpv-2.dll`.
