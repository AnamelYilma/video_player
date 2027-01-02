# Sun Player

<p align="center">
  <img src="design/logo/sun-player.svg" width="120" alt="Sun Player logo">
</p>

**A small, fast, quiet video and music player for Windows.**

Sun Player shows only the picture until you move the mouse. It starts at once, uses little memory, and keeps every feature one key or one click away, without crowding the screen.

It is written in Rust with plain Win32 and Direct2D, with no web view and no script runtime. Playback is done by `libmpv`, the engine behind mpv.

<p align="center">
  <a href="docs/media/sun-player-video.mp4"><img src="docs/media/sun-player-preview.webp" width="360" alt="Short moving preview of Sun Player: opening a film, changing speed, the pop-up, and resume"></a>
</p>
<p align="center">
  <a href="docs/media/sun-player-video.mp4"><b>▶ Watch the full video with sound (2:08)</b></a><br>
  <sub>Music: "Happy Beats / Business Moves Vol. 1" by Sascha Ende (<a href="https://ende.app">ende.app</a>), <a href="https://creativecommons.org/licenses/by/4.0/">CC BY 4.0</a>, shortened</sub>
</p>

---

## Why it exists

Most Windows players force a choice. Some have every feature but a crowded interface. Others are light but look old and boxy. Heavier players take memory that the PC needs for other work.

Sun Player aims for all three at once:

- **Light.** One small executable of about 0.5 MB. No installer runtime, no background service, no telemetry.
- **Quiet.** Controls fade in when the mouse moves and fade out after about 2.5 seconds. The overlay window is hidden when nothing is shown.
- **Complete.** Speed control, pop-up mode, playlists, audio language choice, subtitles, brightness for dark films, resume, and Amharic and English interface.

## Features

### Playback
- Opens common video and music formats: MP4, MKV, AVI, MOV, WMV, FLV, WebM, M4V, MPEG, TS, M2TS, 3GP, OGV, MP3, FLAC, WAV, M4A, AAC, OGG, Opus, WMA, ALAC, AIFF and APE.
- Resumes where you stopped, for every file you have opened. A small question at the bottom left lets you start again instead.
- Plays the next item automatically. Choose *On*, *Off*, *Shuffle* or *Repeat* (off, one, all).
- Seek with the bar or with `Left` and `Right`.
- Pitch-corrected audio at any speed.
- Shows a clear message when a file is missing or cannot be played.

### Speed
- `C` raises speed by 0.5× up to **8.0×**. `X` lowers it down to 0.5×.
- `Z` switches between 1.0× and the last speed you used.
- **Hold `Alt`** to play at your last speed while the key is held, the way YouTube does. Let go to return to normal speed. `Alt+Tab` and `Alt+F4` still work.
- Pick any speed from the **More** menu.

### Pop-up view
- `P` turns the video into a small, borderless window that keeps its shape while you resize it.
- Drag anywhere on the picture to move it. Resize from any edge or corner.
- Choose *On top while playing*, *Always on top* or *Never on top*. *On top while playing* lets you click your work; the video goes behind it once it is paused and you click elsewhere.
- The playlist button or `L` opens a small list. Pick a video and the list closes.

### Playlists
- `L` opens the playlist beside the video. The video keeps its shape and never sits under the list.
- Playlists are kept between sessions. *Now playing* is built for you; you can make your own.
- **Auto** groups series, so episodes play in order (`E01`, `E02`, `E10`).
- Add files, a whole folder, or drag files and folders into the window.
- Each video shows a small picture taken at 10% of its length, with its duration. Pictures are made one at a time in the background and are kept only while the list is open.
- Hover over the playlist button for a quick view of the next few items.

### Audio and subtitles
- Remembers your preferred audio language and switches to it for the next file.
- `A` cycles audio tracks without stopping playback.
- `S` cycles subtitles, including *Off*. Add a subtitle file from the menu.
- Subtitle style: size, height, and color and opacity for the text and its background.
- Hover over the volume button for a volume bar.
- Styled subtitles (ASS/SSA) keep their own style until you change a style setting.

### Brightness for dark films
- `9` brightens the video, `0` lowers it, `B` cycles through the steps.
- Range 100% to 200%, only applied to the video. Your screen and the controls are not changed.

### Interface and language
- No title bar. Minimise, maximise and close appear with the controls; drag the top strip to move the window.
- Full screen with `F` or double-click.
- Keyboard-only use: `Tab` moves between controls, `Enter` presses them, `Esc` closes the open menu first, and closes the player when nothing is open.
- English and Amharic. Follows the Windows display language. You can force one in `settings.json` (`language_override`).

### Storage
- Settings, resume positions and playlists are saved in `%LOCALAPPDATA%\video-player\`.
- Every save writes a temporary file first, then replaces the old one, so a crash during a save does not corrupt your data.

## Keyboard shortcuts

| Key | Action |
|---|---|
| `Space` or `K` | Play / pause |
| `C` / `X` | Speed up / down (0.5× steps, up to 8.0×) |
| `Z` | Switch between 1.0× and your last speed |
| Hold `Alt` | Play at your last speed while held |
| `Left` / `Right` | Seek −5 s / +5 s |
| `Up` / `Down`, mouse wheel | Volume (0–200%) |
| `M` | Mute / unmute |
| `A` | Next audio language |
| `S` | Next subtitle track |
| `9` / `0` | Brighter / darker video (20–200%) |
| `B` | Cycle video brightness |
| `R` | Picture shape: fit, fill screen, stretch, 16:9, 4:3, 21:9 |
| `N` | Next item in the playlist |
| `P` | Pop-up view on / off |
| `L` | Playlist panel on / off |
| `F` or double-click | Full screen on / off |
| `Tab` / `Enter` | Move between controls / press the focused control |
| `Esc` | Close the menu or panel, then leave full screen, then close the player |
| `Ctrl+O` | Select files |
| `Ctrl+Shift+O` | Add a folder |

## Install

### Windows installer (recommended)

1. Download `SunPlayerSetup.exe`.
2. Run it. It needs no administrator password and installs for your account only.
3. Open Sun Player from the Start menu or by searching for it.

The installer adds Sun Player to *Open with* for the video and music types above. To make it the default, open *Settings → Apps → Default apps* and choose Sun Player.

Requires 64-bit Windows 10 or 11.

### Build from source

You need:
- [Rust](https://rustup.rs) (stable, edition 2024)
- Visual Studio 2022 Build Tools with the C++ workload and the Windows 11 SDK
- `libmpv-2.dll` (LGPL build): place it next to the executable, or in `%LOCALAPPDATA%\player-dev\mpv\`

```powershell
.\scripts\check-env.ps1          # checks the tools above
cargo build --release
.\target\release\video-player.exe "C:\Videos\film.mkv"
```

To build the installer, install [Inno Setup 6](https://jrsoftware.org/isinfo.php) and run:

```powershell
.\scripts\build-installer.ps1    # writes target\installer\SunPlayerSetup.exe
```

## Test

```powershell
cargo test --workspace           # unit tests
cargo clippy --workspace --all-targets
cargo fmt --all --check
powershell -ExecutionPolicy Bypass -File .\tools\make-test-media.ps1   # makes small test files
powershell -ExecutionPolicy Bypass -File .\tools\bench.ps1             # compares with plain mpv
```

`bench.ps1` plays the same 1080p file in Sun Player and in plain mpv, then prints the memory and CPU difference. The target is no more than +25 MB of memory and +1 percentage point of CPU.

## How it is built

| Crate | Purpose |
|---|---|
| `crates/contracts` | Shared types and constants |
| `crates/util` | Natural sort, time and speed formatting, media detection |
| `crates/text` | English and Amharic text, Windows language lookup |
| `crates/library` | Playlists, Auto grouping, resume positions, safe storage |
| `crates/app` | Windows, `libmpv` wrapper, Direct2D drawing, pop-up, thumbnails |

Design rules are in [DESIGN.md](DESIGN.md). Technical plan is in [PLAN.md](PLAN.md). Decisions and their reasons are in [docs/DECISIONS.md](docs/DECISIONS.md).

The only crate dependency is `windows` (Microsoft's Rust bindings). `libmpv` is loaded at run time, not linked.

## Roadmap

These are not in version 1. A feature is added only when it keeps the app light.

**Planned or considered**
- A-B repeat
- Sleep timer
- Screenshot key
- Timeline thumbnails on the seek bar
- Night sound (quieter loud parts)
- Intro skip
- Gapless playback and volume levelling
- Album art and lyrics for music
- Equaliser

**Not planned**
- Keyboard media keys (rejected on purpose)
- Editing, downloading, online catalogues and accounts
- macOS, Linux and phones

## Current limits

- **Music and video play one at a time.** Sun Player does not play a music file and a video together.
- **No file size limit in the app.** The limit is your memory and disk. Large 4K files were tested for picture making, but full playback of the largest test file was not checked.
- **Tested on one PC only** (Windows 11, 64-bit). Please report problems on other systems.
- **Not checked yet:** drag and drop of folders, shuffle and repeat during long runs, subtitles on screen in every format, sound quality, and a second monitor.

## Licence

Not chosen yet. Until a licence is added, the code is not free to copy or reuse.

`libmpv-2.dll` is licensed under the LGPL. Its notice is in [installer/THIRD-PARTY.txt](installer/THIRD-PARTY.txt). The installer does not link `libmpv` into the app, so you can replace the DLL with your own build.
