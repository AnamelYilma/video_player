use std::path::PathBuf;

/// Design tokens from DESIGN.md (sRGB hex).
pub mod colors {
    pub const ACCENT: u32 = 0xF2B33D;
    pub const PANEL: u32 = 0x161616;
    pub const ROW_ACTIVE: u32 = 0x262626;
    pub const DIVIDER: u32 = 0x333333;
    pub const TRACK: u32 = 0x8A8A8A;
    pub const TEXT_1: u32 = 0xF5F5F5;
    pub const TEXT_2: u32 = 0xB8B8B8;
    pub const WHITE: u32 = 0xFFFFFF;
    pub const BLACK: u32 = 0x000000;
    pub const MUSIC_BG: u32 = 0x141414;
    pub const SWITCH_OFF: u32 = 0x5C5C5C;
    pub const SWITCH_KNOB_ON: u32 = 0x111111;
    pub const FIELD_BG: u32 = 0x0E0E0E;
    pub const OUTLINE_BTN: u32 = 0x6B6B6B;

    pub const SHAPE_ALPHA: f32 = 0.62;
    pub const EDGE_ALPHA: f32 = 0.45;
    pub const PRESS_ALPHA: f32 = 0.18;
    pub const HOVER_ALPHA: f32 = 0.12;
}

/// Logical size and timing constants from DESIGN.md.
pub mod metrics {
    pub const MIN_WINDOW_W: i32 = 360;
    pub const MIN_WINDOW_H: i32 = 240;
    pub const NARROW_HIDE_NEXT_W: f32 = 640.0;
    pub const PANEL_OVERLAY_THRESHOLD_W: f32 = 800.0;
    pub const PANEL_MIN_W: f32 = 300.0;
    pub const PANEL_WIDTH_FRAC: f32 = 0.25;
    pub const PANEL_HEADER_H: f32 = 52.0;
    pub const PANEL_FOOTER_H: f32 = 52.0;
    pub const PANEL_ITEM_VIDEO_H: f32 = 72.0;
    pub const PANEL_ITEM_MUSIC_H: f32 = 44.0;
    pub const THUMB_W: f32 = 80.0;
    pub const THUMB_H: f32 = 45.0;
    pub const THUMB_PX_W: u32 = 208;
    pub const THUMB_PX_H: u32 = 117;

    pub const BTN_SIZE: f32 = 36.0;
    pub const BTN_RADIUS: f32 = 18.0;
    pub const ICON_BTN_PX: f32 = 22.0;
    pub const ICON_PANEL_PX: f32 = 18.0;
    pub const ICON_CHEVRON_PX: f32 = 16.0;
    pub const SEEKBAR_CENTRE_FROM_BOTTOM: f32 = 52.0;
    pub const SEEKBAR_H: f32 = 4.0;
    pub const SEEKBAR_KNOB_D: f32 = 12.0;
    pub const SEEKBAR_HIT_H: f32 = 24.0;
    pub const CONTROLS_BOTTOM: f32 = 4.0;
    pub const WINDOW_BUTTONS_TOP: f32 = 12.0;
    pub const CONTROLS_SIDE: f32 = 16.0;
    pub const RESIZE_EDGE: f32 = 12.0;
    pub const RESIZE_CORNER: f32 = 32.0;
    /// Window buttons plus the space above them; the rest of the strip moves the window.
    pub const TITLE_STRIP_H: f32 = 48.0;

    pub const MORE_MENU_W: f32 = 312.0;
    pub const MORE_MENU_BOTTOM: f32 = 72.0;
    pub const HOVER_VIEW_W: f32 = 296.0;
    pub const MENU_RADIUS: f32 = 12.0;
    pub const MENU_PAD: f32 = 8.0;
    pub const MENU_ROW_H: f32 = 44.0;
    pub const MENU_ROW_RADIUS: f32 = 8.0;

    pub const POPUP_DEFAULT_W: i32 = 480;
    pub const POPUP_DEFAULT_MARGIN: i32 = 40;
    pub const POPUP_MIN_W: i32 = 224;
    pub const POPUP_HIDE_LABEL_W: f32 = 400.0;

    pub const HIDE_DELAY_MS: u64 = 2500;
    pub const FADE_MS: u64 = 200;
    pub const HOVER_OPEN_MS: u64 = 150;
    pub const HOVER_CLOSE_MS: u64 = 250;
    pub const TOAST_MS: u64 = 900;
    pub const RESUME_ASK_MS: u64 = 4000;
    pub const OPEN_FADE_MS: u64 = 220;

    pub const HOVER_FADE_MS: u64 = 120;
    pub const VOLUME_BAR_H: f32 = 176.0;
    pub const SUB_SIZE_MIN: i32 = 50;
    pub const SUB_SIZE_MAX: i32 = 300;
    pub const SUB_OPACITY_MIN: i32 = 0;

    pub const SPEED_MIN: f64 = 0.5;
    pub const SPEED_MAX: f64 = 8.0;
    pub const SPEED_STEP: f64 = 0.5;
    pub const VOLUME_MIN: i32 = 0;
    pub const VOLUME_MAX: i32 = 200;
    pub const VOLUME_STEP: i32 = 5;
    pub const LIGHT_MIN: i32 = 20;
    pub const LIGHT_MAX: i32 = 200;
    pub const LIGHT_STEP: i32 = 10;
    pub const LIGHT_MENU_STEP: i32 = 20;
    pub const SEEK_STEP_SECS: f64 = 5.0;
}

/// All 19 icons in `design/icons/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IconId {
    Play,
    Pause,
    Next,
    Volume,
    Mute,
    Playlist,
    Popup,
    More,
    Fullscreen,
    Window,
    Close,
    ChevronRight,
    Back,
    Down,
    Up,
    Plus,
    Minimize,
    Maximize,
    Restore,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Amharic,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepeatMode {
    #[default]
    Off,
    One,
    All,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::One,
            Self::One => Self::All,
            Self::All => Self::Off,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PopupOnTop {
    #[default]
    WhilePlaying,
    Always,
    Never,
}

impl PopupOnTop {
    pub fn next(self) -> Self {
        match self {
            Self::WhilePlaying => Self::Always,
            Self::Always => Self::Never,
            Self::Never => Self::WhilePlaying,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Music,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WindowRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Picture shapes: (keep the shape, crop 0..=1, forced shape or "-1" for the file's own).
/// Fit, fill (crops), stretch, then fixed shapes for files that were saved with a wrong one.
pub const PICTURE_MODES: [(bool, f64, &str); 6] = [
    (true, 0.0, "-1"),
    (true, 1.0, "-1"),
    (false, 0.0, "-1"),
    (true, 0.0, "16:9"),
    (true, 0.0, "4:3"),
    (true, 0.0, "21:9"),
];

/// Colors offered for subtitle text and its background. Settings hold the index.
pub const SUB_COLORS: [u32; 7] = [
    0xFFFFFF, 0xFFE14D, 0x8CF08C, 0x7FD4FF, 0xFF8A8A, 0x808080, 0x000000,
];

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub volume: i32,
    pub muted: bool,
    pub speed: f64,
    pub last_non_one_speed: f64,
    pub preferred_audio_lang: Option<String>,
    pub video_light: i32,
    pub auto_playlist: bool,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub play_next: bool,
    pub popup_rect: Option<WindowRect>,
    pub main_rect: Option<WindowRect>,
    pub main_maximized: bool,
    pub language_override: Option<Language>,
    /// Percent of the normal size.
    pub sub_size: i32,
    /// 0 is the bottom of the picture, 100 the top.
    pub sub_position: i32,
    pub sub_color: i32,
    pub sub_opacity: i32,
    pub sub_back_color: i32,
    pub sub_back_opacity: i32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            volume: 100,
            muted: false,
            speed: 1.0,
            last_non_one_speed: 2.0,
            preferred_audio_lang: None,
            video_light: 100,
            auto_playlist: true,
            shuffle: false,
            repeat: RepeatMode::Off,
            play_next: true,
            sub_size: 100,
            sub_position: 0,
            sub_color: 0,
            sub_opacity: 100,
            sub_back_color: 6,
            sub_back_opacity: 60,
            popup_rect: None,
            main_rect: None,
            main_maximized: false,
            language_override: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ResumeEntry {
    pub position_secs: f64,
    pub duration_secs: f64,
    pub finished: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlaylistItem {
    pub path: PathBuf,
    pub name: String,
    pub kind: MediaKind,
    pub duration_secs: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub is_now_playing: bool,
    pub items: Vec<PlaylistItem>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackInfo {
    pub id: i64,
    pub title: Option<String>,
    pub lang: Option<String>,
    pub selected: bool,
    pub external: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Missing,
    CannotPlay,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppError {
    pub message: String,
}

impl AppError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for AppError {}
