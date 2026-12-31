# Architectural Decisions

## 1. D3D11 Output Mode (`window` instead of `composition`)

- **Tested:** On this PC (Intel UHD Graphics 620, `mpv v0.42.0-321-g26d96d409`), both our app and plain `mpv.com` fail with `--vo=gpu-next --gpu-context=d3d11 --d3d11-output-mode=composition`:
  `[vo/gpu-next] Failed to get height and width!` -> `Video: no video`.
- **Decision:** Use `vo=gpu-next`, `gpu-context=d3d11`, `d3d11-output-mode=window` (flip-model D3D11 swap chain + `libplacebo`).
- **Layering:** Controls/menu/hover/toast/music/empty/error render into an owned `WS_POPUP | WS_EX_LAYERED | WS_EX_NOACTIVATE` window (`overlay_hwnd`) positioned over `video_hwnd`. When nothing is shown, `overlay_hwnd` is hidden with `SW_HIDE`.
- **Verified result:** `VO: [gpu-next] 1920x1080 d3d11[nv12]`, `RAM 188.4 MB` (`−52.9 MB` vs plain `mpv.exe`), `CPU 2.67%` (`−0.13 pp` vs plain `mpv.exe`), clean exit.

## 2. Single External Dependency

- Only `windows` (`0.101.0`) is used across the entire 5-crate workspace.
- JSON parser/writer, natural sort, series matcher, subtitle scanner, SVG vector icon paths, and `libmpv` loader are hand-written in small focused Rust modules.
- Result: release binary `video-player.exe` is **0.45 MB** (excluding `libmpv-2.dll`, which is loaded dynamically at runtime).

## 3. Disabled Unused libmpv Scripts

- Set `load-scripts=no`, `ytdl=no`, and `input-media-keys=no` (PRD §6 rejects media keys).
- Saves startup time and ~50 MB RAM compared to default plain `mpv.exe`.

## 4. Video Window Proc

- Registered `video_wnd_proc` directly as `VPlayerVideo`'s window class proc instead of calling `SetWindowLongPtrW(GWLP_WNDPROC)` on itself, eliminating a self-recursion crash (`0xC000041D`).
- `ShowWindow(main_hwnd, SW_SHOW)` runs before `MpvPlayer::new` so `vo=gpu-next` receives valid window dimensions immediately.

## 5. Long Paths & Atomic Storage

- Embedded `crates/app/app.manifest` with `<longPathAware>true</longPathAware>`.
- Settings and library writes use PID-scoped `.tmp` -> `sync_all()` -> `rename()` with brief retry on `PermissionDenied`.
