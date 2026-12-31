# Product requirements: lightweight video and music player for Windows

| | |
|---|---|
| Name | Not chosen yet |
| Version covered | 1.0 |
| Status | Ready for design (step 2), then build (step 3) |
| Last updated | 31 December 2026 |

This file says what the product must do and how we know it does it. `PLAN.md` says how it is built. `DESIGN.md`, created in step 2, says how it looks. If they disagree, this file wins on behaviour, `PLAN.md` on technology and `DESIGN.md` on appearance. Only the owner changes this file.

## 1. Problem

Windows players force a choice. PotPlayer has the features the owner loves, but its interface is crowded. mpv is light and shows almost nothing, but its controls look boxy and old. Heavier players use memory the PC needs for other work.

## 2. Goal

A player that opens at once, shows only the video, has the few features that matter, and barely touches the PC's memory.

Priorities, highest first. When two conflict, the higher one wins.

1. **Light:** RAM first, then CPU, then storage.
2. **Quiet:** nothing on screen that was not asked for.
3. **Complete:** every feature below, hidden until needed.
4. **Beautiful:** modern, minimalist, high quality.

## 3. Who it is for

- **The owner first:** watches films, series and anime, often with several audio languages, often in a small pop-up while working, and changes speed constantly.
- **People with modest PCs** who need their memory for other apps.
- **People who record their screen** while a video plays and want no clutter in the recording.

## 4. Main situations

1. I double-click an episode. It opens at once and continues where I stopped.
2. I speed up a slow part with `C`, press `Z` to hear one sentence normally, and press `Z` again to return to my speed.
3. I open a folder with a whole series. The episodes play in order, one after another.
4. I switch a Korean film to its English audio, and the next film starts in English by itself.
5. I put the video in a small pop-up over my work. When I pause and click my work, it goes behind.
6. My screen is dimmed and the film is dark. I brighten only the video.
7. I play a music folder on shuffle with the window minimised.

## 5. Requirements

All are required for version 1.

### Speed

also when people hold alt it goes two times speed like youtube future also so it becoem holder but when they release it stop but his speed deifine by what peopel seat last speed it zimila with z but it work by hold only

| ID | Requirement | Accepted when |
|---|---|---|
| SPD-1 | `C` raises the speed by 0.5 | From 1.0, pressing twice gives 2.0. It stops at 4.0 |
| SPD-2 | `X` lowers the speed by 0.5 | From 1.0, pressing once gives 0.5. It stops there |
| SPD-3 | `Z` switches between normal and the last speed | At 2.0: `Z` gives 1.0, `Z` gives 2.0. It works the same below normal, at 0.5 |
| SPD-4 | Natural voices | Speech at 2.0 is not higher in pitch |

### Playback

| ID | Requirement | Accepted when |
|---|---|---|
| PLY-1 | Plays video and music | Every common format in the generated test set plays |
| PLY-2 | Jump with Left and Right | Each press moves 5 seconds |
| PLY-3 | Resume | A reopened file continues where it stopped. A finished file starts from the beginning |
| PLY-4 | Volume with mouse wheel and Up and Down | Both work, up to 200% |
| PLY-5 | Video light | The video brightens while the rest of the screen stays the same. One action resets it |
| PLY-6 | Drag and drop | A dropped file opens. A dropped folder becomes a playlist |

### Audio language and subtitles

| ID | Requirement | Accepted when |
|---|---|---|
| LNG-1 | Switch audio language | One key changes it without stopping the film |
| LNG-2 | Remember the language | The next file starts in it when it has it |
| LNG-3 | Subtitles | Tracks inside the file can be chosen, and an outside file can be added |
| LNG-4 | Find subtitles by itself | A subtitle with a matching name in the same folder appears. The video never waits for the search, and the search runs once |

### Playlist

The playlist fills in four ways: Auto, chosen files, a whole folder, or the user's own playlist.

| ID | Requirement | Accepted when |
|---|---|---|
| LST-1 | Open a whole folder | All media in it is listed, whatever the names |
| LST-2 | Add only chosen files | Only those are listed |
| LST-3 | Auto: add similar names | A switch, on by default. On: opening one episode of a mixed folder lists the rest of its series and nothing else. Off: only the opened file is listed. Files added by hand stay when it is switched |
| LST-4 | Natural order | Episode 2 comes before episode 10 |
| LST-5 | Side panel | Clicking the playlist button opens a full-height panel, 20% of the window wide. The video moves beside it and is never covered. When empty, it offers to add files or a folder |
| LST-6 | Play next | The next item starts by itself. It can be turned off in the More menu |
| LST-7 | Shuffle and repeat | Shuffle plays everything once before repeating. Repeat offers off, one and all |
| LST-8 | Same for music | LST-1 to LST-7, LST-9 and LST-10 also work with music, without images |
| LST-9 | Small view on hover | Resting the pointer on the playlist button shows a small list of names only. It goes when the pointer leaves |
| LST-10 | Own playlists | The user can create, name and fill a playlist, and move or remove its items. It is still there after a restart |
| LST-11 | Images in the side panel | Each video shows a small image, its name and its length. Images are made once, never delay the video, and are in memory only while the panel is open |

### Pop-up view

| ID | Requirement | Accepted when |
|---|---|---|
| POP-1 | Only the video is visible | The video fills it from corner to corner, with no frame, title or button. The controls appear at the bottom only while the pointer is over it, and go when it leaves or rests for 2.5 seconds |
| POP-2 | On top while playing (default) | Stays above every window while playing. Once paused, it goes behind when another app is clicked |
| POP-3 | Always on top | Stays above, playing or paused |
| POP-4 | Never on top | Behaves like a normal window |
| POP-5 | Move and resize | It can be dragged and keeps the video's shape. Playback does not restart |
| POP-6 | One button | One button in the bottom controls opens the pop-up. Inside the pop-up, each click moves to the next choice: POP-2, POP-3, POP-4, then POP-2 again. The current choice is written beside it |

### Interface

| ID | Requirement | Accepted when |
|---|---|---|
| UI-1 | Clean while playing | With the pointer still, a screen recording contains only the video and its subtitles |
| UI-2 | Thin control line | Moving the pointer shows it with a soft fade. It hides after about 2.5 seconds |
| UI-3 | Everything else behind one button | The menu holds speed, video light, audio language, subtitles, shuffle, repeat and play next. The playlist and the pop-up have their own buttons |
| UI-4 | Readable | Controls are clear over a white scene and a black scene |
| UI-5 | Amharic and English | Follows the Windows language. This is a default the owner has not confirmed |

### Weight

Measured on the owner's PC against plain mpv with the same file and settings.

| ID | Requirement | Target |
|---|---|---|
| PRF-1 | Memory while playing 1080p | At most 25 MB above plain mpv |
| PRF-2 | CPU while playing, controls hidden | Within 1 percentage point of plain mpv |
| PRF-3 | CPU while paused | About 0% |
| PRF-4 | Double-click to first picture, warm start | Under 500 ms |
| PRF-5 | Minimised | No picture work, sound continues |
| PRF-6 | Storage | Our own code under 10 MB, with libmpv reported separately |
| PRF-7 | Nothing left behind | No background process after closing, no telemetry |

### Reliability

| ID | Requirement | Accepted when |
|---|---|---|
| REL-1 | Bad input never crashes it | A missing, damaged or unsupported file shows a short, calm message |
| REL-2 | Nothing is lost | Settings and resume positions survive a crash |
| REL-3 | Real names work | Amharic file names and very long paths open normally |

## 6. Not in version 1

- Keyboard media keys. The owner rejected them.
- Equaliser, lyrics, album art, gapless playback and volume levelling.
- A-B repeat, sleep timer, timeline thumbnails, screenshots, night sound and intro skipping.
- Editing, downloading, online catalogues and accounts.
- Creating a language that is not in the file.
- macOS, Linux and phones.

New ideas go to `docs/IDEAS.md`. A feature that makes the app heavy does not go in.

## 7. Risks

| Risk | What we do |
|---|---|
| Placing controls above mpv's picture behaves differently on some PCs | Prove it first in step 2. Two fallbacks are in `PLAN.md` |
| Memory depends mostly on libmpv and the graphics driver, not our code | Measure against plain mpv, not against a fixed number |
| Four agents build parts that do not fit | Interfaces are frozen in step 2, and each agent owns separate files |
| libmpv's licence limits closed-source distribution | Decide before sharing the app. See `PLAN.md` |

## 8. Decisions still open for the owner

1. The name of the app.
2. The design, chosen in step 2.
3. The keys not discussed yet, listed as defaults in `PLAN.md`.
4. Whether Amharic and English are the right languages.
5. Whether the app is private, free, open source or sold.

## 9. Version 1 is ready when

Every requirement in section 5 has been checked in the running app on Windows and recorded by ID in `docs/ACCEPTANCE.md` as passed or failed, with measured numbers for PRF. A missed target is reported to the owner, never hidden.
