# Technical Plan: Lightweight Windows Video and Music Player

Status: v1 build plan. `PRD.md` wins on behaviour, this file on technology, `DESIGN.md` on appearance.

## 1. Goals and Constraints

- Small, fast, minimalist native Windows app.
- One external Rust crate only: `windows` (0.101.0). No webview, no async runtime, no heavy UI framework, no telemetry.
- Dynamic load of `libmpv-2.dll` (LGPL) at runtime.
  - Release lookup order: next to `.exe`, then `%LOCALAPPDATA%\player-dev\mpv\libmpv-2.dll`.
- Own release binary target: under 10 MB (`opt-level = "s"`, `lto = true`, `codegen-units = 1`, `panic = "abort"`, `strip = true`).

## 2. Rendering and Layering

- One top-level window (`main_hwnd`).
  - Video mode: `video_hwnd` child window hosts `libmpv` via `wid` with:
    - `vo=gpu-next`, `gpu-context=d3d11`, `d3d11-output-mode=composition`
    - `hwdec=auto-safe`, `keep-open=yes`, `audio-pitch-correction=yes`, `osc=no`, `osd-level=0`, `input-default-bindings=no`, `input-vo-keyboard=no`
  - Controls / Menu / Hover / Toast / Error / Empty / Music overlay: owned `WS_POPUP | WS_EX_LAYERED | WS_EX_NOACTIVATE` window (`overlay_hwnd`) drawn with Direct2D + DirectWrite into a premultiplied 32-bit DIB and presented via `UpdateLayeredWindow` with `ULW_ALPHA`.
    - When nothing is visible (controls hidden, no menu, no toast, no error/empty/music), `overlay_hwnd` is hidden (`SW_HIDE`) so zero extra pixels are drawn or captured (`UI-1`).
    - 200 ms linear opacity fade uses `SourceConstantAlpha` without redrawing surfaces.
    - Alpha = 0 pixels pass mouse clicks straight through to the video.
  - Playlist side panel (width >= 800): opaque sibling child window (`panel_hwnd`) on the right side (`max(300, 25% of width)`), drawn with Direct2D. `video_hwnd` shrinks to the remaining width so the panel never covers the video. Under 800 wide, the panel lies over the video.
  - Pop-up view: the same top-level window switches between `WS_OVERLAPPEDWINDOW` and borderless `WS_POPUP`. Playback never restarts. `WM_SIZING` locks aspect ratio (min 224 wide).
- Subtitles: rendered natively by `libmpv` with `sub-ass-override=no` (styled ASS/SSA keep their own style). Margin switches between 32 and 92 logical units when controls show/hide.
- Thumbnails: generated one at a time on a lowest-priority background thread only after playback starts, using a temporary `libmpv` instance (`ao=null`, `vo=image`, 208×117 PNG at 10% duration). Cached in `%LOCALAPPDATA%\video-player\thumbnails\`. Loaded via WIC only while the side panel is open; released when closed.

## 3. Data Storage

Directory: `%LOCALAPPDATA%\video-player\`
- `settings.json` — volume, speed, last non-1.0 speed, audio language, Auto switch, Shuffle, Repeat, Play next, Video light, pop-up rect, main window rect, language override.
- `library.json` — resume positions (path -> seconds, duration, finished flag) and user-created playlists.
- `thumbnails\<hash>.png` — cached 208×117 video thumbnails.

All writes are crash-safe: write to `.tmp`, `sync_all`, then atomic replace (`rename`).

## 4. Keybindings

| Key | Action |
|---|---|
| `Space` / `K` | Play / Pause |
| `C` | Speed +0.5 (max 8.0) |
| `X` | Speed −0.5 (min 0.5) |
| `Z` | Toggle between 1.0 and last non-1.0 speed |
| Hold `Alt` | Temporary last non-1.0 speed (default 2.0); ends on release or any other key (`Alt+Tab`, `Alt+F4` still work) |
| `Left` / `Right` | Seek −5s / +5s |
| `Up` / `Down` / Wheel | Volume ±5% (0–200%) |
| `M` | Mute / unmute |
| `A` | Cycle audio language track without stopping |
| `S` | Cycle subtitle track (Off + tracks) |
| `9` / `0` | Video light +20% / −20% (100%–200%) |
| `B` | Cycle Video light (100%–200%, step 20%) |
| `N` | Next item in playlist |
| `P` | Toggle pop-up view |
| `L` | Toggle playlist side panel |
| `F` / Double-click | Toggle fullscreen |
| `Tab` | Show controls and move focus |
| `Enter` | Activate focused control |
| `Esc` | Close open menu/panel, then exit fullscreen |
| `Ctrl+O` | Select files |
| `Ctrl+Shift+O` | Add folder |

## 5. Workspace Crates

| Crate | Purpose |
|---|---|
| `crates/contracts` | Shared types, enums, constants, frozen interfaces |
| `crates/util` | Natural sort, time/speed format, media detection, series stem matching, SVG icon definitions |
| `crates/text` | English & Amharic strings (`DESIGN.md` §13) and Windows UI locale lookup |
| `crates/library` | Playlists, Auto grouping, resume positions, crash-safe JSON storage, one-shot subtitle finder |
| `crates/app` | Win32 windows, `libmpv` runtime wrapper, Direct2D UI, pop-up view, thumbnails, drag-and-drop |

## 6. Licensing Note

`libmpv-2.dll` is the LGPL build (`mpv-dev-lgpl`), loaded dynamically at runtime with no static linking. Redistribution of `libmpv-2.dll` requires keeping LGPL notices and source availability for `libmpv` (not for this app's code if dynamically linked).
