Read `PLAN.md` completely first. It describes a very light video and music player for Windows.

This session has two parts. Part A: create three different designs for the player's controls, let me choose, and record the choice so it can be built exactly. Part B: only after I say the design is final, lay the foundation that lets four agents build at the same time without conflicts. Do not start part B before that.

The goal never changes: a very fast, simple, minimalist video and music player for Windows, with a clean interface that does not disturb, holding every feature in the plan, and not eating RAM. Judge every decision against that.

# Part A: design

Put real passion into this. I want to look at it and feel that it is modern, high quality and calm.

## What I want

- Very minimalist. The control line at the bottom should be as thin as a string.
- While a video plays, nothing is on screen except the video. Someone recording their screen should capture no clutter.
- Everything extra sits behind one button. When I press it, a small menu opens with the rest.
- It must hold every feature in the plan and still feel empty.

## What I do not want

- mpv's look. I like how little it shows, but its square, boxy controls are ugly.
- PotPlayer's clutter. I like its thin line, its playlist that appears when I hover at the bottom right, and its clean pop-up view, but it shows too much.
- Anything that looks old, or like a generic template. No gradients, glass, glow, badges or decoration.
- Anything heavy to draw. A native, very light app must be able to render it with simple shapes, few icons and short fades.

## The three designs

Make them truly different ideas, not one layout in three colours. They should differ in where the controls sit, how the timeline works, how the menu and playlist open, and in character. Give each a short name and one sentence saying who it suits.

For each design show these states:

1. Playing, pointer still: only the video.
2. Pointer moving: controls visible.
3. "More" menu open, with speed, video light, audio language, subtitles, shuffle, repeat and the pop-up on-top mode.
4. Playlist open, and playlist empty with a way to add files or a folder.
5. Pop-up view: clean, and with the pointer over it.
6. Music playing, when there is no video.

## How to show them

Build one local HTML page called `design/options.html` that I can open in my browser. It is only a preview, not the app's technology. Put the three designs side by side or one below the other, over the same picture, with buttons to switch between a dark scene and a bright scene. Make them interactive: moving the pointer shows the controls, stopping hides them, the menu and playlist open, and `Z`, `X` and `C` change the speed shown as the plan describes. Use Amharic text in the interface, with a switch to English.

Open it yourself and check every state before showing me: nothing cut off, nothing overlapping, text readable on both scenes, and correct Amharic letters.

## Then let me choose

Tell me in simple English, in a few plain sentences, how the three differ and which one you recommend and why. Then stop and wait for my choice. I may pick one, mix parts of several, or ask for changes. Keep refining until I clearly say it is final.

## When I say it is final

1. Write `DESIGN.md`: every size, spacing, colour, font, icon, timing and state, exact enough that another agent can build it without seeing our conversation. Include the pop-up view, music view, empty and error states, and 100% to 200% display scaling.
2. Save pictures of every state of the chosen design in `design/`, and the icons as SVG files in `design/icons/`.
3. Remove the designs I did not choose.
4. Check that `DESIGN.md` fits `PLAN.md`. If something conflicts, tell me instead of deciding quietly.
5. Commit.

# Part B: foundation

Run `scripts/check-env.ps1` first. If something is missing, stop and tell me to finish step 1.

Four agents will work at the same time in four separate copies. They cannot talk to each other. Everything they must agree on has to be decided here.

1. **Prove the layering.** Build the first way described in section 2 of the plan: mpv's composition swap chain below, one Direct2D control above, in one window. Test playing, pausing, resizing, moving between monitors, full screen, 150% scaling, a fade, an Amharic label, opening a second file, a music file, and minimising. Compare memory, CPU and dropped frames with plain mpv on the same file. If it works, keep it. If not, try the fallbacks in order. Record the results in `docs/DECISIONS.md`.
2. **Skeleton.** A Rust workspace that compiles, with one crate per owner, so nobody edits another agent's files or `Cargo.toml`:

| Path | Owner |
|---|---|
| `crates/contracts` | Nobody. Shared types and interfaces, frozen after this step |
| `crates/app` | Claude: engine, windows, interface |
| `crates/library` | ChatGPT in Codex: playlist, resume, settings |
| `crates/text`, `tools/`, `packaging/`, `README.md` | Gemini in Antigravity: language texts, tests on real media, measuring, packaging |
| `crates/util`, `assets/`, `.github/` | Copilot: helpers, icons, build workflow |

3. **Stand-ins.** Each crate already offers its full interface with simple stand-in behaviour, so every agent can build and test while the others are unfinished.
4. **`docs/CONTRACTS.md`.** The interfaces, the ownership table, error handling, naming, allowed dependencies, and the exact build, format, lint and test commands.
5. **Commit on `main`** with everything building and all tests passing.
6. **Four copies.** Next to this folder, make four full local clones, not worktrees, so each one is independent: `player-claude`, `player-codex`, `player-gemini`, `player-copilot`. In each, create and check out the branch `work/claude`, `work/codex`, `work/gemini` or `work/copilot`. If a folder with that name exists, tell me instead of overwriting it. Run `scripts/check-env.ps1` and the build once in each copy.

Speak to me in simple English, in short plain sentences. Keep code and documents in English. Never say something works unless you ran it.

Finish with one clear line: either "READY for step 3, all four can start", or exactly what is not ready.
