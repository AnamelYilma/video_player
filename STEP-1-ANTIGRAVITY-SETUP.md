Install everything this project needs on this Windows PC and get Rust ready in this repository, so that every AI agent can start coding immediately without installing anything.

The repository and its folder already exist. This is it. Do not create another project folder and do not start a new repository. Creating files or folders is not the job: the job is done only when the tools are really installed and a Rust program builds and runs here.

Read `PRD.md` and `PLAN.md` first, so you know what the tools are for. Do not build app features and do not design anything.

## 1. Install the tools

Check each one first by running it. If it is missing or too old, install it now, from its official source, with `winget` where possible. You have my permission to install everything in this list. If Windows shows an administrator prompt, tell me to click Yes. Do not turn off any Windows security feature.

| Tool | Needed for | Proof |
|---|---|---|
| Git | Version control | `git --version` |
| Microsoft C++ Build Tools, with the C++ workload and a Windows SDK | Rust needs its linker on Windows | A Rust program links |
| Rust stable through `rustup`, target `x86_64-pc-windows-msvc` | The app | `rustc --version`, `cargo --version` |
| `rustfmt` and `clippy` | Clean code | `cargo fmt --version`, `cargo clippy --version` |
| libmpv, 64-bit, 0.41 or newer: the DLL and headers | Plays the video and music | A Rust program loads it |
| Plain mpv, the same version | Comparing memory and CPU | `mpv --version` |
| FFmpeg | Making small test videos | `ffmpeg -version` |

Get libmpv and mpv from one of the build projects linked on mpv's official installation page. Use the normal `x86_64` build, not `v3`, so the app also runs on older PCs.

Keep downloaded tools out of the repository. Put libmpv and mpv in `%LOCALAPPDATA%\player-dev\mpv`, one shared place that every agent can read. The other tools go to their normal install locations.

After installing, open a new terminal and check again, because a terminal that was already open does not see new tools.

## 2. Get Rust ready in this repository

1. A `Cargo.toml` workspace with one small program in `crates/app`. If Rust code already exists here, keep it and adapt to it.
2. `rust-toolchain.toml`, so every agent uses the same Rust version with `rustfmt` and `clippy`.
3. Add Microsoft's `windows` crate with the features for Win32 windows, Direct2D, DirectWrite, Direct3D 11, DXGI and DirectComposition. Build once, so everything is already downloaded.
4. Release settings for a small, fast program.
5. Add to `.gitignore`: build output, DLLs and local files.

The small program does one thing: it loads libmpv from the shared place, prints its version, and confirms that it accepts `vo=gpu-next`, `gpu-context=d3d11` and `d3d11-output-mode=composition`.

## 3. Make it easy for the other agents

- `scripts/check-env.ps1`: checks every tool above and prints OK or MISSING for each, with the command that fixes it.
- `docs/ENVIRONMENT.md`: one short page with the versions, where libmpv is, its licence (GPL or LGPL), and the exact commands to build, run, test, format and lint.

## 4. Prove it

In a new terminal, run all of these and show me the real output:

```
scripts/check-env.ps1
cargo build
cargo run -p app
cargo test
cargo fmt --check
cargo clippy
```

If one fails, fix the cause and run it again. Do not finish with a failing command.

Another agent may be working on the design in this same folder. Do not touch `design/` or `DESIGN.md`. Commit only the files you created or changed, by name, never everything at once.

Talk to me in short, plain English. If this is run again, check what is already done and do only what is missing.

Finish with a table of every tool, its version and OK or MISSING, then one clear line: "READY for step 2", or exactly what I must do.