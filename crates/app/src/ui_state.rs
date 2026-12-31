use contracts::metrics;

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
    EmptyAddFolder,
    EmptySelectFiles,
    MoreRow(usize),
    MoreBack,
    MoreChoice(usize),
    HoverItem(usize),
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
    Subtitles,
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
    pub time_pill: HitRect,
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
        let time_pill = HitRect::new(x, row_y, time_w, btn);

        let group_pad = 6.0 * s;
        let group_w = group_pad * 2.0 + btn * 4.0;
        let group_x = w - side - group_w;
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

/// Computes the pop-up controls geometry (DESIGN.md §10).
pub struct PopupLayout {
    pub seek_rect: HitRect,
    pub seek_y: f32,
    pub seek_x1: f32,
    pub seek_x2: f32,
    pub play_btn: HitRect,
    pub right_group: HitRect,
    pub popup_btn: HitRect,
    pub window_btn: HitRect,
    pub close_btn: HitRect,
    pub show_label: bool,
}

impl PopupLayout {
    pub fn compute(w: f32, h: f32, s: f32, mode_label_w: f32) -> Self {
        let side = 12.0 * s;
        let btn = metrics::BTN_SIZE * s;
        let row_y = h - (8.0 + metrics::BTN_SIZE) * s;
        let seek_y = h - 66.0 * s;
        let seek_hit_h = metrics::SEEKBAR_HIT_H * s;
        let show_label = (w / s) >= metrics::POPUP_HIDE_LABEL_W;

        let play_btn = HitRect::new(side, row_y, btn, btn);
        let pad = 6.0 * s;
        let label_extra = if show_label {
            mode_label_w + 10.0 * s
        } else {
            0.0
        };
        let mode_btn_w = btn + label_extra;
        let group_w = pad * 2.0 + mode_btn_w + btn * 2.0;
        let group_x = (w - side - group_w).max(side + btn + 8.0 * s);
        let right_group = HitRect::new(group_x, row_y, group_w, btn);
        let popup_btn = HitRect::new(group_x + pad, row_y, mode_btn_w, btn);
        let window_btn = HitRect::new(group_x + pad + mode_btn_w, row_y, btn, btn);
        let close_btn = HitRect::new(group_x + pad + mode_btn_w + btn, row_y, btn, btn);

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
            popup_btn,
            window_btn,
            close_btn,
            show_label,
        }
    }
}

pub fn panel_width_px(win_w_px: i32, s: f32) -> i32 {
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
    }

    #[test]
    fn popup_hides_label_under_400() {
        let p_wide = PopupLayout::compute(480.0, 270.0, 1.0, 120.0);
        assert!(p_wide.show_label);
        let p_narrow = PopupLayout::compute(340.0, 192.0, 1.0, 120.0);
        assert!(!p_narrow.show_label);
    }

    #[test]
    fn panel_respects_min_240() {
        assert_eq!(panel_width_px(900, 1.0), 240);
        assert_eq!(panel_width_px(1600, 1.0), 320);
        assert_eq!(panel_width_px(1600, 1.5), 360); // min 240*1.5 = 360 > 320
    }
}
