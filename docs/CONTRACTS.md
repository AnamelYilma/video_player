# Contracts and Ownership

This document defines the shared crate boundaries and build commands.

## Ownership

| Path | Responsibility |
|---|---|
| `crates/contracts` | Shared types, constants, error enum, enums for settings/UI/playback |
| `crates/util` | Pure helpers: natural sort, formatting, media extensions, series grouping stem, SVG icon paths |
| `crates/text` | Localized UI strings (`en`, `am`) and Windows language detection |
| `crates/library` | Playlists, Auto similar-name scan, resume store, atomic JSON store, sidecar subtitle finder |
| `crates/app` | Win32 windowing, libmpv dynamic loader, Direct2D renderer, pop-up, thumbnails, drag-and-drop |

## Rules

- Only `windows` is allowed as an external crate dependency.
- No panics on bad input files, invalid JSON, or missing folders.
- All file paths use UTF-16 (`Path` / `PathBuf` / `OsStr`) so Amharic names and long paths work cleanly.
- Settings and library writes use write-temp → flush → rename.
- All visual numbers follow `DESIGN.md`.

## Commands

```powershell
.\scripts\check-env.ps1
cargo fmt --check
cargo clippy --workspace --all-targets
cargo test --workspace
cargo build --release
```
