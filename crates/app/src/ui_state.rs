use contracts::{MediaKind, metrics};
use windows::Win32::UI::WindowsAndMessaging::{
    HTBOTTOM, HTBOTTOMLEFT, HTBOTTOMRIGHT, HTLEFT, HTRIGHT, HTTOP, HTTOPLEFT, HTTOPRIGHT,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HitRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl HitRect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && px <= self.x + self.w && py >= self.y && py <= self.y + self.h
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlId {
    SeekBar,
    PlayPause,
    Next,
    Volume,
    Playlist,
    Popup,
    More,
    Fullscreen,
    PopupWindow,
    PopupClose,
    WinMinimize,
    WinMaximize,
    WinClose,
    EmptyAddFolder,
    EmptySelectFiles,
    MoreRow(usize),
    MoreBack,
    MoreChoice(usize),
    HoverItem(usize),
    VolumeBar,
    StyleSlider(usize),
    StyleColor(usize, usize),
    ResumeOk,
    ResumeStartAgain,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelHit {
    TitleDropdown,
    ClosePanel,
    PickerItem(usize),
    ItemPlay(usize),
    ItemMoveUp(usize),
    ItemRemove(usize),
    AddButton,
    AddSelectFiles,
    AddFolder,
    AddNewPlaylist,
    AutoSwitch,
    EditDone,
    NameField,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MorePage {
    Root,
    Speed,
    Audio,
    VideoLight,
    Picture,
    Subtitles,
    SubStyle,
    Shuffle,
    Repeat,
    PlayNext,
}

#[derive(Debug, Clone)]
pub struct HitZone<T> {
    pub rect: HitRect,
    pub id: T,
}

/// Computes the main controls geometry (scaled to physical pixels with scale factor `s`).
pub struct MainLayout {
    pub seek_rect: HitRect,
    pub seek_y: f32,
    pub seek_x1: f32,
    pub seek_x2: f32,
    pub play_btn: HitRect,
    pub next_btn: Option<HitRect>,
    pub vol_btn: HitRect,
    pub time_pill: Option<HitRect>,
    pub right_group: HitRect,
    pub playlist_btn: HitRect,
    pub popup_btn: HitRect,
    pub more_btn: HitRect,
    pub fullscreen_btn: HitRect,
}

impl MainLayout {
    pub fn compute(w: f32, h: f32, s: f32, time_text_w: f32) -> Self {
        let side = metrics::CONTROLS_SIDE * s;
        let btn = metrics::BTN_SIZE * s;
        let gap = 8.0 * s;
        let row_y = h - (metrics::CONTROLS_BOTTOM + metrics::BTN_SIZE) * s;
        let seek_y = h - metrics::SEEKBAR_CENTRE_FROM_BOTTOM * s;
        let seek_hit_h = metrics::SEEKBAR_HIT_H * s;
        let logical_w = w / s;

        let play_btn = HitRect::new(side, row_y, btn, btn);
        let mut x = side + btn + gap;

        let next_btn = if logical_w >= metrics::NARROW_HIDE_NEXT_W {
            let r = HitRect::new(x, row_y, btn, btn);
            x += btn + gap;
            Some(r)
        } else {
            None
        };

        let vol_btn = HitRect::new(x, row_y, btn, btn);
        x += btn + gap;

        let time_pad = 18.0 * s;
        let time_w = (time_text_w + time_pad * 2.0).max(80.0 * s);
        let group_pad = 6.0 * s;
        let group_w = group_pad * 2.0 + btn * 4.0;
        let group_x = w - side - group_w;
        let time_pill = (x + time_w + gap <= group_x).then(|| HitRect::new(x, row_y, time_w, btn));
        let right_group = HitRect::new(group_x, row_y, group_w, btn);
        let playlist_btn = HitRect::new(group_x + group_pad, row_y, btn, btn);
        let popup_btn = HitRect::new(group_x + group_pad + btn, row_y, btn, btn);
        let more_btn = HitRect::new(group_x + group_pad + btn * 2.0, row_y, btn, btn);
        let fullscreen_btn = HitRect::new(group_x + group_pad + btn * 3.0, row_y, btn, btn);

        Self {
            seek_rect: HitRect::new(
                side,
                seek_y - seek_hit_h * 0.5,
                (w - side * 2.0).max(1.0),
                seek_hit_h,
            ),
            seek_y,
            seek_x1: side,
            seek_x2: (w - side).max(side + 1.0),
            play_btn,
            next_btn,
            vol_btn,
            time_pill,
            right_group,
            playlist_btn,
            popup_btn,
            more_btn,
            fullscreen_btn,
        }
    }
}

/// Volume bar above its button: (panel, track). The panel touches the button, so the pointer can
/// travel between them without leaving.
pub fn volume_bar(btn: HitRect, s: f32) -> (HitRect, HitRect) {
    let h = (metrics::VOLUME_BAR_H * s).min((btn.y - 8.0 * s).max(60.0 * s));
    let panel = HitRect::new(btn.x, btn.y - h, btn.w, h);
    let top = 38.0 * s;
    let track = HitRect::new(
        btn.x + btn.w * 0.5 - 2.0 * s,
        panel.y + top,
        4.0 * s,
        (h - top - 20.0 * s).max(1.0),
    );
    (panel, track)
}

/// The continue question, at the left above the timeline.
pub struct ResumeAskLayout {
    pub pill: HitRect,
    /// Left out when the window is too narrow for it.
    pub question: Option<HitRect>,
    pub ok_btn: HitRect,
    pub again_btn: HitRect,
}

impl ResumeAskLayout {
    /// Takes the widths of the three texts.
    pub fn compute(w: f32, h: f32, side: f32, s: f32, question: f32, ok: f32, again: f32) -> Self {
        let btn_h = metrics::BTN_SIZE * s;
        let pad = 14.0 * s;
        let (ok_w, again_w) = (ok + pad * 2.0, again + pad * 2.0);
        let question_w = pad + question + 4.0 * s;
        let fits = side * 2.0 + question_w + ok_w + again_w <= w;
        let lead = if fits { question_w } else { 0.0 };
        let y = h - metrics::MORE_MENU_BOTTOM * s - btn_h;
        Self {
            pill: HitRect::new(side, y, lead + ok_w + again_w, btn_h),
            question: fits.then(|| HitRect::new(side + pad, y, question + 4.0 * s, btn_h)),
            ok_btn: HitRect::new(side + lead, y, ok_w, btn_h),
            again_btn: HitRect::new(side + lead + ok_w, y, again_w, btn_h),
        }
    }
}

/// Track of a slider row in the subtitle style page.
pub fn style_track(row: HitRect, s: f32) -> HitRect {
    HitRect::new(
        row.x + 14.0 * s,
        row.y + row.h - 13.0 * s,
        (row.w - 28.0 * s).max(1.0),
        4.0 * s,
    )
}

/// Computes the pop-up controls geometry (DESIGN.md §10).
pub struct PopupLayout {
    pub seek_rect: HitRect,
    pub seek_y: f32,
    pub seek_x1: f32,
    pub seek_x2: f32,
    pub play_btn: HitRect,
    pub right_group: HitRect,
    pub playlist_btn: HitRect,
    pub popup_btn: HitRect,
    pub window_btn: HitRect,
    pub close_btn: HitRect,
    pub show_label: bool,
}

impl PopupLayout {
    pub fn compute(w: f32, h: f32, s: f32, mode_label_w: f32) -> Self {
        let side = 12.0 * s;
        let btn = metrics::BTN_SIZE * s;
        let row_y = h - (metrics::CONTROLS_BOTTOM + metrics::BTN_SIZE) * s;
        let seek_y = h - metrics::SEEKBAR_CENTRE_FROM_BOTTOM * s;
        let seek_hit_h = metrics::SEEKBAR_HIT_H * s;
        let pad = 6.0 * s;
        let label_w = mode_label_w + 10.0 * s;
        let fixed_w = side * 2.0 + btn * 5.0 + 8.0 * s + pad * 2.0;
        let show_label = (w / s) >= metrics::POPUP_HIDE_LABEL_W && fixed_w + label_w <= w;

        let play_btn = HitRect::new(side, row_y, btn, btn);
        let label_extra = if show_label { label_w } else { 0.0 };
        let mode_btn_w = btn + label_extra;
        let group_w = pad * 2.0 + mode_btn_w + btn * 3.0;
        let group_x = (w - side - group_w).max(side + btn + 8.0 * s);
        let right_group = HitRect::new(group_x, row_y, group_w, btn);
        let playlist_btn = HitRect::new(group_x + pad, row_y, btn, btn);
        let popup_btn = HitRect::new(group_x + pad + btn, row_y, mode_btn_w, btn);
        let window_btn = HitRect::new(popup_btn.x + mode_btn_w, row_y, btn, btn);
        let close_btn = HitRect::new(window_btn.x + btn, row_y, btn, btn);

        Self {
            seek_rect: HitRect::new(
                side,
                seek_y - seek_hit_h * 0.5,
                (w - side * 2.0).max(1.0),
                seek_hit_h,
            ),
            seek_y,
            seek_x1: side,
            seek_x2: (w - side).max(side + 1.0),
            play_btn,
            right_group,
            playlist_btn,
            popup_btn,
            window_btn,
            close_btn,
            show_label,
        }
    }
}

/// Which edge or corner of a `w` x `h` window the client point resizes. A corner is a full
/// square, except over a control, where only the thin edge resizes and the control stays usable.
pub fn resize_edge(x: i32, y: i32, w: i32, h: i32, s: f32, over_control: bool) -> Option<u32> {
    let edge = (metrics::RESIZE_EDGE * s).round() as i32;
    let corner = (metrics::RESIZE_CORNER * s).round() as i32;
    // The button row reaches almost to the bottom edge, so only the space under it resizes there.
    let bottom_edge = if over_control {
        (metrics::CONTROLS_BOTTOM * s).round() as i32
    } else {
        edge
    };
    let (left, right) = (x < corner, x >= w - corner);
    let (top, bottom) = (y < corner, y >= h - corner);
    let in_edge = x < edge || x >= w - edge || y < edge || y >= h - bottom_edge;
    let in_corner = (left || right) && (top || bottom);
    if !in_edge && (!in_corner || over_control) {
        return None;
    }
    Some(match (left, right, top, bottom) {
        (true, _, true, _) => HTTOPLEFT,
        (_, true, true, _) => HTTOPRIGHT,
        (true, _, _, true) => HTBOTTOMLEFT,
        (_, true, _, true) => HTBOTTOMRIGHT,
        (true, ..) => HTLEFT,
        (_, true, ..) => HTRIGHT,
        (_, _, true, _) => HTTOP,
        _ => HTBOTTOM,
    })
}

/// Height of a playlist row in logical units. The pop-up is too low for rows with images.
pub fn panel_row_h(kind: MediaKind, compact: bool) -> f32 {
    if kind == MediaKind::Video && !compact {
        metrics::PANEL_ITEM_VIDEO_H
    } else {
        metrics::PANEL_ITEM_MUSIC_H
    }
}

/// How far the list of playlists scrolls in a panel `h` high.
pub fn picker_max_scroll(count: usize, h: f32, s: f32) -> f32 {
    let menu_h = (count as f32 * metrics::MENU_ROW_H + 16.0) * s;
    (menu_h - (h - metrics::PANEL_HEADER_H * s)).max(0.0)
}

pub fn panel_width_px(win_w_px: i32, s: f32) -> i32 {
    // Too narrow for the panel and the controls side by side: the panel takes the whole window.
    if (win_w_px as f32) < metrics::NARROW_HIDE_NEXT_W * s {
        return win_w_px;
    }
    let min_px = (metrics::PANEL_MIN_W * s).round() as i32;
    let frac_px = (win_w_px as f32 * metrics::PANEL_WIDTH_FRAC).round() as i32;
    frac_px.max(min_px).min((win_w_px as f32 * 0.65) as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_next_when_narrow() {
        let wide = MainLayout::compute(1280.0, 720.0, 1.0, 90.0);
        assert!(wide.next_btn.is_some());
        let narrow = MainLayout::compute(600.0, 360.0, 1.0, 90.0);
        assert!(narrow.next_btn.is_none());
        assert!(narrow.time_pill.is_some());
        // Smallest window: the time goes, and the buttons do not overlap.
        let min = MainLayout::compute(metrics::MIN_WINDOW_W as f32, 240.0, 1.0, 90.0);
        assert!(min.time_pill.is_none());
        assert!(min.vol_btn.x + min.vol_btn.w <= min.right_group.x);
        let pop = PopupLayout::compute(metrics::POPUP_MIN_W as f32, 126.0, 1.0, 120.0);
        assert!(pop.play_btn.x + pop.play_btn.w <= pop.right_group.x);
        assert!(pop.right_group.x + pop.right_group.w <= metrics::POPUP_MIN_W as f32);
    }

    #[test]
    fn volume_bar_sits_on_its_button() {
        let l = MainLayout::compute(1280.0, 720.0, 1.0, 90.0);
        let (panel, track) = volume_bar(l.vol_btn, 1.0);
        assert_eq!(panel.y + panel.h, l.vol_btn.y);
        assert!(track.y > panel.y && track.y + track.h < panel.y + panel.h);
        // Smallest window: still inside it.
        let l = MainLayout::compute(metrics::MIN_WINDOW_W as f32, 240.0, 1.0, 90.0);
        assert!(volume_bar(l.vol_btn, 1.0).0.y >= 0.0);
    }

    #[test]
    fn resume_question_stays_above_the_timeline() {
        let l = ResumeAskLayout::compute(1280.0, 720.0, 16.0, 1.0, 140.0, 22.0, 76.0);
        let bar = MainLayout::compute(1280.0, 720.0, 1.0, 90.0).seek_rect;
        assert!(l.question.is_some());
        assert!(l.pill.y + l.pill.h <= bar.y);
        assert_eq!(l.again_btn.x + l.again_btn.w, l.pill.x + l.pill.w);
        // Smallest pop-up: only the two buttons, inside the window.
        let w = metrics::POPUP_MIN_W as f32;
        let l = ResumeAskLayout::compute(w, 126.0, 12.0, 1.0, 140.0, 22.0, 76.0);
        assert!(l.question.is_none());
        assert!(l.pill.y >= 0.0 && l.pill.x + l.pill.w <= w - 12.0);
    }

    #[test]
    fn popup_hides_label_under_400() {
        let p_wide = PopupLayout::compute(480.0, 270.0, 1.0, 120.0);
        assert!(p_wide.show_label);
        let p_narrow = PopupLayout::compute(340.0, 192.0, 1.0, 120.0);
        assert!(!p_narrow.show_label);
        // A long choice is left out instead of pushing `close` outside.
        let p_long = PopupLayout::compute(400.0, 225.0, 1.0, 200.0);
        assert!(!p_long.show_label);
        assert!(p_long.close_btn.x + p_long.close_btn.w <= 400.0);
    }

    #[test]
    fn resize_edges_and_corners() {
        let at = |x, y| resize_edge(x, y, 1000, 600, 1.0, false);
        assert_eq!(at(500, 300), None);
        assert_eq!(at(15, 300), None);
        assert_eq!(at(3, 300), Some(HTLEFT));
        assert_eq!(at(996, 300), Some(HTRIGHT));
        assert_eq!(at(500, 2), Some(HTTOP));
        assert_eq!(at(500, 597), Some(HTBOTTOM));
        assert_eq!(at(20, 2), Some(HTTOPLEFT));
        assert_eq!(at(998, 20), Some(HTTOPRIGHT));
        assert_eq!(at(3, 580), Some(HTBOTTOMLEFT));
        assert_eq!(at(980, 598), Some(HTBOTTOMRIGHT));
        assert_eq!(at(970, 570), Some(HTBOTTOMRIGHT));
        assert_eq!(at(960, 560), None);
        assert_eq!(at(1005, 598), Some(HTBOTTOMRIGHT)); // just outside
        assert_eq!(resize_edge(970, 570, 1000, 600, 1.0, true), None);
        assert_eq!(
            resize_edge(995, 570, 1000, 600, 1.0, true),
            Some(HTBOTTOMRIGHT)
        );
        assert_eq!(resize_edge(14, 300, 1000, 600, 1.5, false), Some(HTLEFT));
        // A button near the bottom edge is clickable over its whole height.
        assert_eq!(resize_edge(500, 592, 1000, 600, 1.0, true), None);
        assert_eq!(resize_edge(500, 597, 1000, 600, 1.0, true), Some(HTBOTTOM));
    }

    #[test]
    fn popup_playlist_shows_rows_and_reaches_every_playlist() {
        let row = panel_row_h(MediaKind::Video, true);
        assert!((230.0 - metrics::PANEL_HEADER_H) / row > 3.0);
        assert_eq!(picker_max_scroll(2, 230.0, 1.0), 0.0);
        assert_eq!(picker_max_scroll(5, 230.0, 1.0), 58.0);
    }

    #[test]
    fn panel_respects_min_width() {
        assert_eq!(panel_width_px(900, 1.0), 300);
        assert_eq!(panel_width_px(400, 1.0), 400);
        assert_eq!(panel_width_px(1600, 1.0), 400);
        assert_eq!(panel_width_px(1600, 1.5), 450); // min 300*1.5 = 450 > 400
    }
}
