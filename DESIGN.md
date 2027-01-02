# Design: video and music player for Windows

Status: final, approved by the owner on 31 December 2026.

This file says how the app looks and moves. `PRD.md` wins on behaviour and `PLAN.md` on technology. Pictures of every state are in `design/`, icons in `design/icons/`. If a picture and a number here disagree, the number wins.

## 1. Direction

- **Product:** a very light player for someone who watches series in several languages, often in a small pop-up over their work.
- **Character:** calm, exact, familiar. The controls follow the layout people know from YouTube.
- **Rule:** nothing is on screen except the video until the pointer moves.
- **Not allowed:** gradients, glass, blur, glow, shadows, badges, controls in the middle of the picture. Everything is a flat shape, an icon, text or a short fade.

## 2. Units and display scaling

All sizes are in logical units, where 1 unit is 1 pixel at 100% scaling. Pictures are drawn at 1280 x 720 units.

- At 125%, 150%, 175% and 200%, multiply every size by the scale, including text and icons. Support per-monitor scaling: when the window moves to another monitor, redraw at the new scale.
- Snap edges of rectangles and lines to whole physical pixels. Lines and edges are never thinner than 1 physical pixel.
- Draw icons from vector paths, never from scaled bitmaps.

## 3. Colours

| Name | Value | Used for |
|---|---|---|
| `accent` | `#F2B33D` | Played part of the line, selected item, Auto switch when on, pop-up choice |
| `shape` | black, 62% opaque | Round buttons, time, button group, messages, subtitle background |
| `panel` | `#161616` | Menu, hover view, side panel. Always solid |
| `row-active` | `#262626` | Item playing now, row under the pointer, image not ready yet |
| `divider` | `#333333` | 1-unit lines inside the side panel |
| `track` | `#8A8A8A` | Part of the line not played yet |
| `edge` | black, 45% opaque | 1-unit outline around the line and its knob, so they are clear on a white film |
| `text-1` | `#F5F5F5` | Main text. Icons and text on `shape` are `#FFFFFF` |
| `text-2` | `#B8B8B8` | Values, lengths, second lines |
| `press` | white, 18% opaque | Behind a button whose menu or panel is open |
| `hover` | white, 12% opaque | Behind a button under the pointer |
| `switch-off` | `#5C5C5C` | Auto switch when off, scroll bar |
| `field` | `#0E0E0E`, 1-unit border `#8A8A8A` | Playlist name box |
| `music` | `#141414` | Background when there is no picture |
| `black` | `#000000` | Space around the video, empty and error states |

There is one theme. It does not follow the Windows light or dark setting.

## 4. Text

| Use | Size / line height | Weight |
|---|---|---|
| Buttons, menu rows, names, time | 15 / 20 | 400 |
| Length under a name | 13 / 20 | 400 |
| Side panel title | 15 / 20 | 600 |
| Empty title, error title, speed message | 18 / 28 | 600 |
| Subtitles, at a video height of 720 | 28 / 36 | 600 |
| Song name, full window | 64 / 77 | 600 |
| Song name, pop-up | 28 / 36 | 600 |

- **Fonts:** Segoe UI Variable Text, then Segoe UI. Amharic: Ebrima (it has regular and bold only, so 600 uses bold). Korean: Malgun Gothic. All come with Windows, so the app ships no font.
- Times and counts use equal-width digits, so they do not jump.
- Text is one line. A name that is too long ends with "…", and its full name shows in a tooltip.
- Subtitles scale with the video height: 3.9% of it, never under 14 units. Subtitles that carry their own style keep it until the user changes a style setting.

## 5. Icons

The files are in `design/icons/`: 24 x 24 grid, 1.75 stroke, round ends, one colour. Draw at 22 units in buttons. In rows and the side panel draw at 16 (`chevron-right`) or 18 (`back`, `down`, `plus`, `up`, `close`).

`play` `pause` `next` `volume` `mute` `playlist` `popup` `more` `fullscreen` `window` `close` `chevron-right` `back` `down` `up` `plus` `minimize` `maximize` `restore`

Every icon button is 36 x 36 with an 18 radius (44 and 22 in the side panel), has a tooltip and has a name for screen readers.

## 6. Main window controls

Pictures `01`, `02`, `03`.

**The line.** 16 from the left, right edge 16 from the right. 4 high, radius 2, centre 52 above the bottom. Knob: circle, 12 across. The clickable area is 24 high. Click or drag anywhere on it to jump.

**The buttons.** One row, 36 high, 4 above the bottom, 16 from the sides.

- **Left,** 8 apart: `play`/`pause`, `next`, `volume`, each on its own `shape` circle. Then the time, `12:04 / 47:30`, on a `shape` with 18 padding left and right and radius 22. From one hour, write `1:02:04`.
- **Right,** one `shape` with 6 padding left and right and radius 22, no space between: `playlist`, `popup`, `more`, `fullscreen`.

**Window buttons.** There is no Windows title bar. `minimize`, `maximize`/`restore` and `close` sit at the top right, 16 from the right and 12 from the top, in one `shape` like the group below, with icons at 18. They show and hide with the controls, always show on the empty and error screens, and are not drawn in full screen. The top 56 of the window drags it; double-click there maximises.

**Volume.** Hovering the button opens a vertical bar above it, 176 high, on `panel`: the number, then a track from 0 to 200 with a mark at 100. Click or drag it. Clicking the button mutes and unmutes, and the icon changes to `mute`. The wheel over the video and Up and Down change it, up to 200%, and show the message in section 11.

**Narrow windows.** The window is at least 360 x 240. Under 640 wide, hide `next`, and the side panel takes the whole window. When the time does not fit, hide it. If the menu is taller than the window, it scrolls.

## 7. Showing and hiding

- Moving the pointer over the window shows the controls. They hide 2.5 seconds after the last movement, or as soon as the pointer leaves the window. The pointer hides with them.
- They stay while the menu, the hover view or the line is in use. With the side panel open, the panel stays and only the controls hide.
- Fade in and out: 200 ms, linear, opacity only. Nothing slides. If Windows animations are off, show and hide at once.
- While hidden, the controls are not drawn at all.
- Tab shows the controls and moves between them in reading order. The focused control has a 2-unit white outline inside its edge. Esc closes the open menu or panel, then leaves full screen, then closes the player.

## 8. More menu

Pictures `04`, `05`.

312 wide, 16 from the right, bottom edge 72 above the bottom. `panel`, radius 12, padding 8. Rows are 44 high with 12 padding left and right, radius 8.

- **First page:** name on the left, current value in `text-2` and `chevron-right` on the right. Order: Speed, Audio language, Video light, Picture, Subtitles, Shuffle, Repeat, Play next.
- **Choices page:** clicking a row replaces the page. The first row is `back` and the name. Choices start 42 from the left, with the selected one in `accent`. Choosing one applies it and returns to the first page.
- **Choices:** Speed 0.5 to 8.0 in steps of 0.5. Video light 20% to 200% in steps of 20 (keys `9` and `0`: 10); 100% is the film as it is. It works like a lamp: black stays black and bright parts do not burn out. Picture: Fit, Fill screen, Stretch, 16:9, 4:3, 21:9; each start is Fit. Audio language: the tracks in the file. Subtitles: Off, the tracks, Add a file. Shuffle: Off, On. Repeat: Off, One, All. Play next: On, Off.
- Clicking outside, or `more` again, closes it.

## 9. Playlist

### Hover: small view

Picture `06`. Resting the pointer on `playlist` for 150 ms shows it. 296 wide, 16 from the right, bottom edge 72 above the bottom, `panel`, radius 12, padding 8. It shows up to 5 names around the playing one: number, 12 space, name, in rows of 44. No images. It closes 250 ms after the pointer leaves both the button and the view. Clicking a name plays it.

### Click: side panel

Pictures `07` to `11`. Clicking `playlist` opens and closes it. It closes the hover view and the menu.

- **Size:** right side, full height, 25% of the window width and never under 300. `panel`, no radius.
- **Video:** it moves into the remaining width and keeps its shape, with `black` around it. The panel never covers it. The controls use the remaining width. Under 800 wide, the panel lies over the video instead.
- **Header, 52 high:** list name with `down`, 12 from the left; `close` on the right. Clicking the name opens the list of playlists under the header, in rows of 44: Now playing first, then the user's own, with the current one in `accent`.
- **Item, 72 high, 12 padding:** image 80 x 45 with radius 6, with the length on a dark label in its corner; 12 space; name in 14, on up to 3 lines. Playing now: `row-active` behind it and the name in `accent`. Along the bottom of the image, a 3-high `accent` line shows how much was watched. Other shapes of video fill the image and are cropped.
- **Music items:** 44 high, number and name on up to 2 lines, no image.
- **Footer, 52 high, `divider` above:** `plus` and Add on the left. On the right, the Auto switch in Now playing, or Edit in an own playlist.
- **Add:** opens three rows of 44 above the footer: Select files, Add folder, New playlist. Added files go into the list that is open. A file already in it is not added twice.
- **Auto switch:** 34 x 20, radius 10, 12-unit knob 4 from the edge. On: `accent` with a `#111111` knob on the right. Off: `switch-off` with a white knob on the left.
- The list scrolls with the wheel and opens at the playing item.

### Own playlist

Picture `10`. New playlist creates an empty one named "Playlist 2", "Playlist 3" and so on, in edit mode. In edit mode the title becomes a name box (36 high, radius 8), every item gets `up` and `close` buttons of 36 x 36 on its right side, and Edit becomes Done in `accent`. Removing an item never deletes the file.

### Images

- Make each image once, at 208 x 117 pixels, from a frame at 10% of the length. Save it in the app's local data folder.
- Make them one at a time, at low priority, and never before the video has started.
- Load only the images in view, and only while the panel is open. Release them when it closes. Twelve images are about 1.2 MB.
- Until one is ready, show `row-active` in its place.

## 10. Pop-up

Pictures `12` to `15`, `17`.

- **Look:** only the video, corner to corner. No frame, title, radius or shadow. It opens clean.
- **Opening:** `popup` in the main controls opens it in "On top while playing", with the side panel and menu closed. First time: 480 wide in the video's shape, 40 from the right and bottom of the work area. Later: its last place and size. At least 320 wide.
- **Pointer over it:** the controls fade in as in section 7. They go when the pointer leaves, or after 2.5 seconds without movement.
- **Controls:** the line, 12 from the sides, centre 52 above the bottom. Below it, 4 above the bottom and 12 from the sides: `play`/`pause` on the left; on the right one `shape` with `playlist`, the `popup` button and the current choice in `accent`, then `window`, then `close`. Under 400 wide, or when it does not fit, hide the written choice and keep it in the tooltip.
- **Playlist:** `playlist` or `L` opens a small form of the side panel over the video: the header, then only rows of 44 with number and name, as for music. No images, Add, Auto or Edit. Under 640 wide it covers the whole pop-up. Clicking an item plays it and closes the list.
- **One button, three choices:** each click on `popup` moves to the next: On top while playing, Always on top, Never on top, then the first again.
- `window` returns to the main window at the same second. `close` closes the player.
- Drag anywhere on the video to move it. Drag an edge (12 units deep) or corner (a 32-unit square) to resize it, the same as the normal window; it keeps the video's shape.

## 11. Messages, subtitles, music, empty and error

- **Message,** picture `20`: when a key or the wheel changes speed, volume or time, show the new value alone in the centre, just above the line: `shape`, 40 high, radius 20, 18 padding. Example: `2.0×`, `120%`, `12:09`. It fades after 900 ms. While `Alt` is held, it stays until release. The controls do not appear.
- **Continue question:** a file that was not finished starts at its saved place. With the first picture, one `shape` appears at the left, 16 from the side (12 in the pop-up), bottom edge 72 above the bottom, 36 high, radius 18: "Continue from 12:19?", then `OK` in `accent`, then Start again in white. It fades after 4 seconds, which means continue. It stays while the pointer is on a button. `OK` closes it. Start again plays from the beginning. Without room for the question, only the two buttons show.
- **Subtitles,** pictures `18`, `19`: centred, bottom of the text 32 above the bottom of the video. When the controls show, move to 72. Background `shape`, padding 2 and 10, radius 4. They hide under an open menu only if they would touch it. The Style page (menu, Subtitles, last row) sets size 50 to 300%, height 0 (bottom) to 100 (top), and color and opacity for the text and its background; the picture changes while dragging. Any change also replaces the colors, sizes and places written inside the subtitle file. Both opacity sliders cover 0 to 100%. A thin outline fades as the background becomes more opaque. The Aa sample previews both colors over gray.
- **Music,** pictures `16`, `17`: background `music`, song name 32 from the left and 112 above the bottom, in the full window. In the pop-up it is 16 from the left and 12 from the top. The controls behave as with video.
- **Empty playlist,** picture `11`: "Nothing here yet", a filled Add folder button (`text-1` with `#111111` text), an outlined Select files button (1-unit `#6B6B6B`), then "Or drop them here". Buttons are 44 high, radius 22.
- **Error,** picture `21`: on `black`, centred: "This file cannot be played" or "This file is no longer there", with the file name in `text-2` below. No technical text and no window to close. The playlist and Next still work.
- **Opening a file:** the window stays black, with no text and no loading sign. The first picture fades in over 220 ms.

## 12. Keys that the design depends on

`Z`, `X`, `C`, Left, Right, Up, Down and the wheel work as in `PRD.md`. Every other key is in `PLAN.md`.

**Holding `Alt`** plays at the last speed used that was not 1.0, or 2.0 if there was none. Releasing it returns to the speed before. It does not count as a new "last speed". It must not open the Windows window menu, and it ends at once if another key is pressed, so Alt+Tab and Alt+F4 still work.

## 13. Words

| English | Amharic |
|---|---|
| Speed | ፍጥነት |
| Audio language | የድምፅ ቋንቋ |
| Video light | የቪዲዮ ብርሃን |
| Picture | የምስል ቅርጽ |
| Fit | ሙሉው ይታይ |
| Fill screen | ማያውን ሙላ |
| Stretch | ወጥር |
| Subtitles | የግርጌ ጽሑፍ |
| Shuffle | አደባልቅ |
| Repeat | ድገም |
| Play next | ቀጣዩን አጫውት |
| Off / On | ጠፍቷል / በርቷል |
| One / All | አንዱን / ሁሉንም |
| Add a file | ፋይል ጨምር |
| Now playing | አሁን የሚጫወት |
| My playlist | የእኔ ዝርዝር |
| Add | ጨምር |
| Select files | ፋይሎች ምረጥ |
| Add folder | አቃፊ ጨምር |
| New playlist | አዲስ ዝርዝር |
| Auto | በራሱ |
| Edit / Done | አስተካክል / ጨርስ |
| Nothing here yet | እስካሁን ምንም የለም |
| Or drop them here | ወይም ወደዚህ ጎትት |
| On top while playing | ሲጫወት ከላይ |
| Always on top | ሁልጊዜ ከላይ |
| Never on top | ከላይ አይሁን |
| This file cannot be played | ይህን ፋይል ማጫወት አልተቻለም |
| This file is no longer there | ፋይሉ ከቦታው የለም |
| Continue from 12:19? | ከ 12:19 ይቀጥል? |
| OK | እሺ |
| Start again | ከመጀመሪያው |

The owner has not yet checked the Amharic words.

## 14. Details the owner has not seen or decided

These were filled in so the design is complete. They can change without changing the design: the message, error and pop-up music states; Auto on by default; `close` in the pop-up closing the player; narrow-window rules; image size and the 10% frame; holding `Alt` with other keys.
