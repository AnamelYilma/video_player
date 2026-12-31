# Acceptance Record (v1.0)

Recorded after workspace build, 33 unit tests, 3 independent code audits (Design, Functionality, System/Performance), fix pass, and live 1080p playback benchmark against plain `mpv.exe`.

## Automated & Measured Checks

| Check | Result | Evidence |
|---|---|---|
| Environment (`scripts/check-env.ps1`) | **PASS** | All 10 tools `[OK]` |
| Workspace unit tests (`cargo test --workspace`) | **PASS** | 33 passed, 0 failed (`app`: 3, `library`: 17, `text`: 3, `util`: 10) |
| Release build (`cargo build --release --workspace`) | **PASS** | Built cleanly |
| `PRF-1` Memory playing 1080p (target ≤ +25 MB vs plain mpv) | **PASS** | **188.4 MB** vs 241.3 MB (**−52.9 MB**) |
| `PRF-2` CPU playing, controls hidden (target ≤ +1 pp vs plain mpv) | **PASS** | **2.67%** vs 2.80% (**−0.13 pp**) |
| `PRF-4` First video frame init (target < 500 ms) | **PASS** | `VO: [gpu-next] 1920x1080 d3d11[nv12]` at `0.435s` in mpv log |
| `PRF-6` Own binary size (target < 10 MB) | **PASS** | **0.45 MB** (`target/release/video-player.exe`); `libmpv-2.dll` 99.4 MB external LGPL |
| `PRF-7` Clean exit / zero leftover process / zero telemetry | **PASS** | `CloseMainWindow()` exited cleanly (`OK (clean exit)`) |

## Independent Audit Status (Fixed in Code)

| Area | Fixed Bugs |
|---|---|
| Rendering / Playback | Fixed `d3d11-output-mode=composition` failure (`window` flip-model), self-recursive `video_wnd_proc` (`0xC000041D`), `ShowWindow` before `mpv` init, `panel_wnd_proc` `WM_PAINT` `ValidateRect` (100% CPU spin), `WM_MOVE` overlay sync |
| Functionality | Fixed `volume-max=200`, drag-and-drop on video/panel/overlay, pop-up edge `WM_NCHITTEST` resize + real screen drag coords, overlay hover-leave hiding, `pending_sidecar_subs` race before `FileLoaded`, EOF double-skip guard + `RepeatMode::One`, short-clip (`<= 15s`) resume, multi-file `Ctrl+O`/drop/CLI (`LST-2`), Auto OFF anchor preservation (`LST-3`), `More` menu click-outside & scroll clamp, `SeekBar` capture, `Alt` inside edit mode & toast clear, `longPathAware` manifest |
| Design & Perf | Exact rounded `r=2` SVG icons (`fullscreen`, `popup`, `window` bottom=19), `sub-scale-by-window=no` + exact pixel sizing + overlap hiding under `More`, rounded `r=6` clipped thumbnails + 3px progress bar, non-overlapping `More` menu labels/values, `#5C5C5C` panel scroll bar, auto-scroll to current item, 200ms toast fade, `WM_SETCURSOR` hidden cursor, cached D2D brush/stroke/text-format/typography, removed per-frame playlist clone, lazy WIC init, PID-scoped atomic writes, cancel flag on background threads |

## Needs Quick Human Desktop Check

Because automated headless runs cannot visually inspect desktop pixels or hear audio:
- `UI-1`: Screen recording with pointer still confirms only video + subtitles.
- `SPD-4`: Listen at `2.0×` / `0.5×` to confirm natural voice pitch.
- `UI-4` / `UI-5`: Visually check `white-scene.mp4`, `dark-scene.mp4`, and Amharic wording (`DESIGN.md` §13).
- `POP-2..5`: Confirm drag, aspect-locked resize, and focus drop when paused in *On top while playing*.
- `PRF-3` / `PRF-5`: Check CPU while paused and minimized with audio playing.
- Known deferred polish (noted from Design Tester): native hover tooltips / UI Automation screen-reader names, exact rounded-corner `2/10` subtitle pill (currently libmpv opaque-box), and editing-box text caret.
