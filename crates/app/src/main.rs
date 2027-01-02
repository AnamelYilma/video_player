#![windows_subsystem = "windows"]

mod d2d;
mod dialogs;
mod icons;
mod mpv;
mod pgs;

enum SubtitleResult {
    Sidecars(PathBuf, Vec<PathBuf>),
    Converted(PathBuf),
}
mod render;
mod ui_state;

use contracts::{
    ErrorKind, Language, MediaKind, PopupOnTop, RepeatMode, Settings, TrackInfo, WindowRect,
    metrics,
};
use d2d::{D2DContext, LayeredSurface, PanelSurface};
use library::{Library, find_sidecar_subtitles, normalize_path_key};
use mpv::{MpvEventKind, MpvPlayer, WM_MPV_WAKEUP};
use render::{PanelRenderState, RenderState, render_overlay, render_side_panel};
use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::Instant;
use text::{Strings, detect_windows_language, picture_label, popup_mode_label, strings};
use ui_state::{
    ControlId, HitRect, HitZone, MorePage, PanelHit, panel_row_h, panel_width_px, picker_max_scroll,
};
use util::{
    aspect_locked_size, detect_media_kind, display_name, format_light, format_speed, format_time,
    format_volume, lang_matches, step_speed, toggle_z_speed,
};
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWM_WINDOW_CORNER_PREFERENCE, DWMWA_BORDER_COLOR, DWMWA_COLOR_NONE,
    DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DwmSetWindowAttribute,
};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, CreateSolidBrush, GetMonitorInfoW, HBRUSH, MONITOR_DEFAULTTONEAREST,
    MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromRect, MonitorFromWindow, ScreenToClient,
    UpdateWindow, ValidateRect,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_LOWEST,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForWindow,
    GetSystemMetricsForDpi, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetCapture, GetKeyState, ReleaseCapture, SetCapture, SetFocus, TME_LEAVE, TRACKMOUSEEVENT,
    TrackMouseEvent, VK_CONTROL, VK_DOWN, VK_ESCAPE, VK_F4, VK_LEFT, VK_MENU, VK_RETURN, VK_RIGHT,
    VK_SHIFT, VK_SPACE, VK_TAB, VK_UP,
};
use windows::Win32::UI::Shell::{DragAcceptFiles, DragFinish, DragQueryFileW, HDROP};
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GWL_STYLE, GetClientRect,
    GetCursorPos, GetMessageW, GetParent, GetWindowLongPtrW, GetWindowPlacement, GetWindowRect,
    HTCAPTION, HTCLIENT, HTTRANSPARENT, HWND_NOTOPMOST, HWND_TOP, HWND_TOPMOST, IDC_ARROW,
    IsZoomed, KillTimer, LoadCursorW, LoadIconW, MINMAXINFO, MSG, PostMessageW, PostQuitMessage,
    RegisterClassExW, SC_MAXIMIZE, SC_MINIMIZE, SC_RESTORE, SM_CXPADDEDBORDER, SM_CYSIZEFRAME,
    SPI_GETCLIENTAREAANIMATION, SW_HIDE, SW_SHOW, SW_SHOWMAXIMIZED, SW_SHOWMINIMIZED,
    SW_SHOWNOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    SWP_SHOWWINDOW, SendMessageW, SetCursor, SetForegroundWindow, SetTimer, SetWindowLongPtrW,
    SetWindowPlacement, SetWindowPos, SetWindowTextW, ShowWindow, SystemParametersInfoW,
    TranslateMessage, WINDOWPLACEMENT, WM_APP, WM_CHAR, WM_CLOSE, WM_DESTROY, WM_DPICHANGED,
    WM_GETMINMAXINFO, WM_KEYDOWN, WM_KEYUP, WM_KILLFOCUS, WM_LBUTTONDBLCLK, WM_LBUTTONDOWN,
    WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL, WM_MOVE, WM_NCCALCSIZE, WM_NCHITTEST,
    WM_NCLBUTTONDOWN, WM_NCMOUSEMOVE, WM_PAINT, WM_SETCURSOR, WM_SETTINGCHANGE, WM_SIZE, WM_SIZING,
    WM_SYSCOMMAND, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER, WNDCLASSEXW, WNDPROC,
    WPF_RESTORETOMAXIMIZED, WS_CAPTION, WS_CHILD, WS_CLIPCHILDREN, WS_CLIPSIBLINGS, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_OVERLAPPEDWINDOW, WS_POPUP, WS_VISIBLE,
};
use windows::core::{PCWSTR, w};

const WM_SUBS_FOUND: u32 = WM_APP + 43;
const WM_THUMB_READY: u32 = WM_APP + 44;
const WM_VIDEO_MOUSE: u32 = WM_APP + 45;
const WM_VIDEO_WHEEL: u32 = WM_APP + 46;
const WM_VIDEO_DBLCLK: u32 = WM_APP + 47;
const WM_VIDEO_LEAVE: u32 = WM_APP + 48;
const WM_OPEN_DIALOG: u32 = WM_APP + 49;
const WM_DROPFILES_MSG: u32 = 0x0233;
const WM_MOUSELEAVE_MSG: u32 = 0x02A3;

const TIMER_HIDE_CONTROLS: usize = 1;
const TIMER_FADE_TICK: usize = 2;
const TIMER_HOVER_OPEN: usize = 3;
const TIMER_HOVER_CLOSE: usize = 4;
const TIMER_TOAST_FADE: usize = 5;
const TIMER_SAVE_RESUME: usize = 7;
const TIMER_SEEK_FLUSH: usize = 8;
const TIMER_VOLUME_CLOSE: usize = 9;
const TIMER_RESUME_ASK: usize = 10;
/// Space between low subtitles and the bottom of the picture.
const SUB_MARGIN: f32 = 32.0;
// Key presses inside this window become one mpv seek (keeps holding Right smooth).
const SEEK_BATCH_MS: u32 = 120;

const APP_ICON_ID: usize = 1; // res/app.rc
const TIME_REDRAW_MS: u128 = 100;

const WMSZ_LEFT: usize = 1;
const WMSZ_TOP: usize = 3;
const WMSZ_BOTTOM: usize = 6;
const SIZE_MINIMIZED: usize = 1;

#[derive(Clone, Copy)]
enum Dialog {
    OpenFiles,
    OpenFolder,
    AddFiles,
    AddFolder,
    AddSubtitle,
}

const DIALOGS: [Dialog; 5] = [
    Dialog::OpenFiles,
    Dialog::OpenFolder,
    Dialog::AddFiles,
    Dialog::AddFolder,
    Dialog::AddSubtitle,
];

struct App {
    main_hwnd: HWND,
    video_hwnd: HWND,
    overlay_hwnd: HWND,
    panel_hwnd: HWND,
    overlay_surf: LayeredSurface,
    panel_surf: Option<PanelSurface>,
    // Must stay after the surfaces: dropping it shuts COM down, and thumbnails still need COM.
    d2d: D2DContext,
    mpv: Option<MpvPlayer>,
    lib: Library,
    settings: Settings,
    lang: Language,
    dpi: u32,
    minimized: bool,

    // Playback state
    playing_path: Option<PathBuf>,
    current_kind: MediaKind,
    paused: bool,
    time_secs: f64,
    last_time_draw: Instant,
    duration_secs: f64,
    video_w: i64,
    video_h: i64,
    audio_tracks: Vec<TrackInfo>,
    sub_tracks: Vec<TrackInfo>,
    file_loaded: bool,
    applied_preferred_audio: bool,
    subs_scan_done: bool,
    pending_sidecar_subs: Vec<PathBuf>,
    eof_handled: bool,
    playback_started_for_thumbs: bool,
    resume_dirty: bool,
    error: Option<(ErrorKind, String)>,

    // UI state
    controls_visible: bool,
    controls_alpha: f32,
    fade_target: f32,
    fade_start: Instant,
    fade_from: f32,
    toast_text: Option<String>,
    toast_alpha: f32,
    toast_sticky: bool,
    toast_fade_start: Option<Instant>,
    /// Where the file continued, until the question about it is answered or fades.
    resume_ask: Option<f64>,
    resume_ask_alpha: f32,
    resume_ask_fade_start: Option<Instant>,
    hover_control: Option<ControlId>,
    hover_from: Option<ControlId>,
    hover_t: f32,
    hover_start: Option<Instant>,
    volume_open: bool,
    /// Volume bar or style slider being dragged.
    slider_drag: Option<ControlId>,
    focused_control: Option<ControlId>,
    seeking_drag: bool,
    seek_pending: f64,
    seek_timer: bool,
    picture_mode: usize,
    /// Black sheet over the picture while a file opens. It fades away on the first frame.
    cover_alpha: f32,
    cover_fade_start: Option<Instant>,
    more_open: bool,
    more_page: MorePage,
    more_scroll: f32,
    more_max_scroll: f32,
    more_menu_rect: Option<HitRect>,
    hover_view_open: bool,
    panel_open: bool,
    panel_picker_open: bool,
    panel_picker_scroll: f32,
    panel_add_open: bool,
    panel_edit_mode: bool,
    panel_edit_name: String,
    panel_scroll: f32,
    panel_max_scroll: f32,
    panel_hover: Option<PanelHit>,

    // Mode state
    popup_mode: bool,
    popup_on_top: PopupOnTop,
    fullscreen: bool,
    saved_placement: Option<WINDOWPLACEMENT>,

    // Alt-hold speed
    alt_held: bool,
    alt_pre_speed: f64,

    // Hit maps
    overlay_hits: Vec<HitZone<ControlId>>,
    panel_hits: Vec<HitZone<PanelHit>>,

    // Async channels & cancellation
    cancel: Arc<AtomicBool>,
    subs_tx: Sender<SubtitleResult>,
    converting: Option<PathBuf>,
    subs_rx: Receiver<SubtitleResult>,
    thumb_tx: Sender<PathBuf>,
    thumb_rx: Receiver<PathBuf>,
    thumbs_queued: HashSet<PathBuf>,
    thumb_worker_busy: bool,
    animations_enabled: bool,
    tracking_video_mouse: bool,
    tracking_overlay_mouse: bool,
    last_pointer: POINT,
    pending_high_surrogate: Option<u16>,
}

thread_local! {
    // Win32 calls such as SetWindowPos send messages back into our window procs while `App` is
    // already borrowed, so the procs must use `try_borrow*` and skip those nested messages.
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

fn read_app<R>(f: impl FnOnce(&App) -> R) -> Option<R> {
    APP.with(|cell| cell.try_borrow().ok().and_then(|g| g.as_ref().map(f)))
}

fn check_animations_enabled() -> bool {
    let mut enabled: i32 = 1;
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_GETCLIENTAREAANIMATION,
            0,
            Some((&mut enabled as *mut i32).cast()),
            Default::default(),
        );
    }
    enabled != 0
}

fn set_cursor_visible(show: bool) {
    unsafe {
        if show {
            if let Ok(c) = LoadCursorW(None, IDC_ARROW) {
                SetCursor(Some(c));
            }
        } else {
            SetCursor(None);
        }
    }
}

fn get_client_size(hwnd: HWND) -> (i32, i32) {
    let mut rc = RECT::default();
    unsafe {
        let _ = GetClientRect(hwnd, &mut rc);
    }
    ((rc.right - rc.left).max(1), (rc.bottom - rc.top).max(1))
}

fn cursor_pos() -> POINT {
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
    }
    pt
}

fn normal_placement(hwnd: HWND) -> WINDOWPLACEMENT {
    let mut wp = WINDOWPLACEMENT {
        length: std::mem::size_of::<WINDOWPLACEMENT>() as u32,
        ..Default::default()
    };
    unsafe {
        let _ = GetWindowPlacement(hwnd, &mut wp);
    }
    wp
}

fn to_window_rect(r: RECT) -> WindowRect {
    WindowRect {
        x: r.left,
        y: r.top,
        width: r.right - r.left,
        height: r.bottom - r.top,
    }
}

/// False when the saved place is on a monitor that is gone, or covers a whole one (old settings).
fn is_usable_rect(r: &WindowRect) -> bool {
    let rc = RECT {
        left: r.x,
        top: r.y,
        right: r.x + r.width,
        bottom: r.y + r.height,
    };
    let mut mi = MONITORINFO {
        cbSize: std::mem::size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    unsafe {
        let mon = MonitorFromRect(&rc, MONITOR_DEFAULTTONULL);
        if mon.is_invalid() || !GetMonitorInfoW(mon, &mut mi).as_bool() {
            return false;
        }
    }
    r.y >= mi.rcMonitor.top && r.height < mi.rcMonitor.bottom - mi.rcMonitor.top
}

fn cursor_inside_window(hwnd: HWND) -> bool {
    let mut pt = POINT::default();
    let mut rc = RECT::default();
    unsafe {
        if GetCursorPos(&mut pt).is_err() || GetWindowRect(hwnd, &mut rc).is_err() {
            return false;
        }
    }
    pt.x >= rc.left && pt.x < rc.right && pt.y >= rc.top && pt.y < rc.bottom
}

fn begin_popup_drag(main_hwnd: HWND) {
    let mut pt = POINT::default();
    unsafe {
        let _ = GetCursorPos(&mut pt);
        let _ = ReleaseCapture();
        let lp = ((pt.y as u16 as usize) << 16) | (pt.x as u16 as usize);
        let _ = SendMessageW(
            main_hwnd,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTCAPTION as usize)),
            Some(LPARAM(lp as isize)),
        );
    }
}

/// Shows a file dialog. `App` must not be borrowed here: the dialog runs its own message loop.
fn run_dialog(owner: HWND, kind: Dialog) {
    let Some(s) = read_app(|a| a.s()) else {
        return;
    };
    let paths: Vec<PathBuf> = match kind {
        Dialog::OpenFiles | Dialog::AddFiles => dialogs::pick_media_files(owner, s),
        Dialog::OpenFolder | Dialog::AddFolder => {
            dialogs::pick_folder(owner, s).into_iter().collect()
        }
        Dialog::AddSubtitle => dialogs::pick_subtitle_file(owner, s).into_iter().collect(),
    };
    if paths.is_empty() {
        return;
    }
    APP.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            match kind {
                Dialog::OpenFiles | Dialog::OpenFolder => app.open_paths(&paths),
                Dialog::AddFiles | Dialog::AddFolder => app.add_to_active(&paths),
                Dialog::AddSubtitle => {
                    if let Some(ref mpv) = app.mpv {
                        mpv.add_sub_file(&paths[0], true);
                    }
                }
            }
        }
    });
}

fn handle_drop_hdrop(hdrop: HDROP) {
    let count = unsafe { DragQueryFileW(hdrop, u32::MAX, None) };
    let mut paths = Vec::new();
    for i in 0..count {
        let len = unsafe { DragQueryFileW(hdrop, i, None) };
        if len > 0 {
            let mut buf = vec![0u16; len as usize + 1];
            unsafe {
                DragQueryFileW(hdrop, i, Some(&mut buf));
            }
            paths.push(PathBuf::from(String::from_utf16_lossy(
                &buf[..len as usize],
            )));
        }
    }
    unsafe {
        DragFinish(hdrop);
    }
    if paths.is_empty() {
        return;
    }
    APP.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            app.open_paths(&paths);
        }
    });
}

fn wheel_delta(wparam: WPARAM) -> i16 {
    ((wparam.0 >> 16) as u16) as i16
}

fn screen_xy(lparam: LPARAM) -> (i32, i32) {
    let (x, y) = mouse_xy(lparam);
    (x as i32, y as i32)
}

fn mouse_xy(lparam: LPARAM) -> (f32, f32) {
    let x = (lparam.0 & 0xFFFF) as i16 as f32;
    let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as f32;
    (x, y)
}

impl App {
    fn scale(&self) -> f32 {
        self.dpi.max(96) as f32 / 96.0
    }

    fn s(&self) -> &'static Strings {
        strings(self.lang)
    }

    fn is_panel_overlay(&self) -> bool {
        let (w, _) = get_client_size(self.main_hwnd);
        self.popup_mode || (w as f32 / self.scale()) < metrics::PANEL_OVERLAY_THRESHOLD_W
    }

    fn video_aspect(&self) -> f64 {
        if self.video_w > 0 && self.video_h > 0 {
            (self.video_w as f64) / (self.video_h as f64)
        } else {
            16.0 / 9.0
        }
    }

    fn is_empty_state(&self) -> bool {
        self.playing_path.is_none()
            && self.error.is_none()
            && self.lib.active_playlist().items.is_empty()
    }

    fn scroll_panel_to_current(&mut self) {
        let Some(cur) = self.lib.current_index else {
            return;
        };
        let s = self.scale();
        // Not the panel: it gets its new height only when it is shown.
        let (_, ph) = get_client_size(self.main_hwnd);
        let footer = if self.popup_mode {
            0.0
        } else {
            metrics::PANEL_FOOTER_H
        };
        let list_h = (ph as f32 - (metrics::PANEL_HEADER_H + footer) * s).max(1.0);
        let mut y = 0.0_f32;
        let mut cur_h = metrics::PANEL_ITEM_VIDEO_H * s;
        for (i, item) in self.lib.active_playlist().items.iter().enumerate() {
            let rh = panel_row_h(item.kind, self.popup_mode) * s;
            if i == cur {
                cur_h = rh;
                break;
            }
            y += rh;
        }
        self.panel_scroll = (y - (list_h - cur_h) * 0.5).max(0.0);
    }

    fn sync_child_windows(&mut self) {
        // WM_DPICHANGED can arrive nested and be skipped, so read the scale again here.
        self.dpi = unsafe { GetDpiForWindow(self.main_hwnd) }.max(96);
        let (w, h) = get_client_size(self.main_hwnd);
        let s = self.scale();
        let show_panel = self.panel_open;
        let overlay_panel = self.is_panel_overlay();
        let panel_w = if show_panel { panel_width_px(w, s) } else { 0 };
        let video_w = if show_panel && !overlay_panel {
            (w - panel_w).max(1)
        } else {
            w
        };
        // Shrink overlay width whenever panel is open so overlay never steals clicks from panel (<800 wide).
        let overlay_w = if show_panel { (w - panel_w).max(1) } else { w };

        unsafe {
            let _ = SetWindowPos(
                self.video_hwnd,
                None,
                0,
                0,
                video_w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            if show_panel {
                let _ = SetWindowPos(
                    self.panel_hwnd,
                    Some(HWND_TOP),
                    w - panel_w,
                    0,
                    panel_w,
                    h,
                    SWP_NOACTIVATE | SWP_SHOWWINDOW,
                );
                if let Some(ref ps) = self.panel_surf {
                    ps.resize(panel_w as u32, h as u32);
                } else {
                    self.panel_surf = PanelSurface::new(
                        &self.d2d.factory,
                        self.panel_hwnd,
                        panel_w as u32,
                        h as u32,
                    )
                    .ok();
                }
            } else {
                let _ = ShowWindow(self.panel_hwnd, SW_HIDE);
                if let Some(ref mut ps) = self.panel_surf {
                    ps.clear_thumbs();
                }
            }
        }

        let _ = self.overlay_surf.resize(overlay_w, h);
        self.update_sub_scale(h);
        self.render_all();
    }

    fn reposition_overlay(&self) {
        if !self.needs_overlay_visible() || self.minimized {
            return;
        }
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            let _ = ClientToScreen(self.video_hwnd, &mut pt);
            let _ = SetWindowPos(
                self.overlay_hwnd,
                None,
                pt.x,
                pt.y,
                0,
                0,
                SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }

    fn update_sub_scale(&self, video_h_px: i32) {
        if let Some(ref mpv) = self.mpv {
            let s = self.scale();
            let min_px = 14.0 * s;
            let px =
                ((video_h_px as f32) * 0.039).max(min_px) * (self.settings.sub_size as f32 / 100.0);
            mpv.set_sub_font_size(px as f64);
            let base = (SUB_MARGIN * s).round() as i64;
            // Low subtitles step up while the controls are on screen.
            let low = (video_h_px * self.settings.sub_position) as f32 / 100.0
                < metrics::MORE_MENU_BOTTOM * s;
            let margin = if low && self.controls_visible && self.controls_alpha > 0.05 {
                (metrics::MORE_MENU_BOTTOM * s).round() as i64
            } else {
                base
            };
            mpv.set_sub_margin_y(margin);
            // Hide subtitles when an open More menu overlaps the subtitle area (DESIGN.md §11).
            let sub_top = video_h_px as f32 - margin as f32 - px * 1.4;
            let overlaps = self.more_open
                && self.more_page != MorePage::SubStyle // The user needs to see the change.
                && self.settings.sub_position < 20
                && self.more_menu_rect.is_some_and(|r| {
                    r.y + r.h >= sub_top && r.x < (get_client_size(self.video_hwnd).0 as f32 * 0.72)
                });
            mpv.set_sub_visible(!overlaps);
        }
    }

    fn needs_overlay_visible(&self) -> bool {
        (self.controls_visible && self.controls_alpha > 0.01)
            || (self.toast_text.is_some() && self.toast_alpha > 0.01)
            || self.resume_ask_alpha > 0.01
            || self.error.is_some()
            || self.cover_alpha > 0.0
            || self.is_empty_state()
            || (self.current_kind == MediaKind::Music && self.playing_path.is_some())
    }

    fn render_all(&mut self) {
        if self.minimized {
            return;
        }
        self.render_overlay_now();
        if self.panel_open {
            self.render_panel_now();
        }
    }

    fn render_overlay_now(&mut self) {
        if self.minimized {
            return;
        }
        if !self.needs_overlay_visible() {
            unsafe {
                let _ = ShowWindow(self.overlay_hwnd, SW_HIDE);
            }
            return;
        }

        let (cw, ch) = get_client_size(self.main_hwnd);
        let show_panel = self.panel_open;
        let ow = if show_panel {
            (cw - panel_width_px(cw, self.scale())).max(1)
        } else {
            cw
        };
        let _ = self.overlay_surf.resize(ow, ch);
        let mut pt = POINT { x: 0, y: 0 };
        unsafe {
            let _ = ClientToScreen(self.video_hwnd, &mut pt);
        }

        let song_title = self
            .playing_path
            .as_deref()
            .map(display_name)
            .unwrap_or_default();
        let error_ref = self.error.as_ref().map(|(k, n)| (*k, n.as_str()));
        let hover_pl = if self.hover_view_open {
            Some(self.lib.active_playlist())
        } else {
            None
        };

        let state = RenderState {
            lang: self.lang,
            s: self.s(),
            scale: self.scale(),
            settings: &self.settings,
            popup_mode: self.popup_mode,
            popup_on_top: self.popup_on_top,
            fullscreen: self.fullscreen,
            maximized: unsafe { IsZoomed(self.main_hwnd) }.as_bool(),
            paused: self.paused,
            time_secs: self.time_secs,
            duration_secs: self.duration_secs,
            is_music: self.current_kind == MediaKind::Music && self.playing_path.is_some(),
            song_title: &song_title,
            controls_visible: self.controls_visible,
            controls_alpha: self.controls_alpha,
            hover_control: self.hover_control,
            hover_from: self.hover_from,
            hover_t: self.hover_t,
            volume_open: self.volume_open,
            focused_control: self.focused_control,
            more_open: self.more_open,
            more_page: self.more_page,
            more_scroll: self.more_scroll,
            hover_view_open: self.hover_view_open,
            panel_open: self.panel_open,
            toast_text: self.toast_text.as_deref(),
            toast_alpha: self.toast_alpha,
            resume_ask: self.resume_ask,
            resume_ask_alpha: self.resume_ask_alpha,
            error: error_ref,
            empty_state: self.is_empty_state(),
            cover_alpha: self.cover_alpha,
            picture_mode: self.picture_mode,
            audio_tracks: &self.audio_tracks,
            sub_tracks: &self.sub_tracks,
            hover_playlist: hover_pl,
            current_index: self.lib.current_index,
        };

        self.overlay_surf.begin_draw();
        let rt = self.overlay_surf.render_target();
        let (max_scroll, menu_rect) = render_overlay(
            &self.d2d,
            &rt,
            &self.overlay_surf.brush,
            ow as f32,
            ch as f32,
            &state,
            &mut self.overlay_hits,
        );
        let _ = self.overlay_surf.end_draw();
        self.more_max_scroll = max_scroll;
        self.more_scroll = self.more_scroll.clamp(0.0, max_scroll);
        self.more_menu_rect = menu_rect;

        unsafe {
            let _ = ShowWindow(self.overlay_hwnd, SW_SHOWNOACTIVATE);
        }
        self.overlay_surf
            .present(self.overlay_hwnd, pt.x, pt.y, 255);
    }

    fn render_panel_now(&mut self) {
        if self.minimized || !self.panel_open {
            return;
        }
        let (pw, ph) = get_client_size(self.panel_hwnd);
        if self.panel_surf.is_none() {
            self.panel_surf =
                PanelSurface::new(&self.d2d.factory, self.panel_hwnd, pw as u32, ph as u32).ok();
        }
        let Some(mut ps) = self.panel_surf.take() else {
            return;
        };
        let mut playlists: Vec<&contracts::Playlist> = vec![&self.lib.now_playing];
        for pl in &self.lib.user_playlists {
            playlists.push(pl);
        }
        let active_idx = playlists
            .iter()
            .position(|p| p.id == self.lib.active_playlist_id)
            .unwrap_or(0);
        let thumb_dir = library::thumbnails_dir();
        let lib_ref = &self.lib;
        let prog_fn = |p: &Path| lib_ref.watch_progress(p);

        let st = PanelRenderState {
            lang: self.lang,
            s: self.s(),
            scale: self.scale(),
            auto_playlist: self.settings.auto_playlist,
            playlists,
            active_idx,
            current_index: self.lib.current_index,
            picker_open: self.panel_picker_open,
            picker_scroll: self.panel_picker_scroll,
            compact: self.popup_mode,
            add_menu_open: self.panel_add_open,
            edit_mode: self.panel_edit_mode,
            edit_name: &self.panel_edit_name,
            scroll_y: self.panel_scroll,
            hover_hit: self.panel_hover,
            thumb_dir: &thumb_dir,
            progress_fn: &prog_fn,
            playing_path: self.playing_path.as_deref(),
        };
        let max_scroll = render_side_panel(
            &self.d2d,
            &mut ps,
            pw as f32,
            ph as f32,
            &st,
            &mut self.panel_hits,
        );
        self.panel_max_scroll = max_scroll;
        self.panel_scroll = self.panel_scroll.clamp(0.0, max_scroll);
        self.panel_surf = Some(ps);
    }

    fn on_pointer_move(&mut self) {
        let pt = cursor_pos();
        // Windows sends WM_MOUSEMOVE without movement when a window under the pointer changes.
        // Hiding the overlay does that, so reacting to it would bring the controls straight back.
        if pt != self.last_pointer {
            self.last_pointer = pt;
            self.show_controls();
        }
    }

    /// The resize edge under a screen point. It reaches inside the picture, because the native
    /// border is invisible and only a few pixels wide.
    fn resize_edge(&self, x: i32, y: i32, over_control: bool) -> Option<u32> {
        if self.fullscreen || unsafe { IsZoomed(self.main_hwnd) }.as_bool() {
            return None;
        }
        let mut pt = POINT { x, y };
        unsafe {
            let _ = ScreenToClient(self.main_hwnd, &mut pt);
        }
        let (w, h) = get_client_size(self.main_hwnd);
        ui_state::resize_edge(pt.x, pt.y, w, h, self.scale(), over_control)
    }

    /// Shows or hides the arrow, but never replaces the resize arrow at an edge or during a drag.
    fn update_cursor(&self, show: bool) {
        let pt = cursor_pos();
        let resizing = unsafe { GetCapture() } == self.main_hwnd;
        if !resizing && self.resize_edge(pt.x, pt.y, false).is_none() {
            set_cursor_visible(show);
        }
    }

    /// The top strip of the main window moves it, in place of the Windows title bar.
    fn in_title_strip(&self, screen_y: i32) -> bool {
        if self.popup_mode || self.fullscreen {
            return false;
        }
        let mut pt = POINT::default();
        unsafe {
            let _ = ClientToScreen(self.main_hwnd, &mut pt);
        }
        screen_y < pt.y + (metrics::TITLE_STRIP_H * self.scale()).round() as i32
    }

    fn show_controls(&mut self) {
        self.reset_hide_timer();
        self.update_cursor(true);
        if self.controls_visible
            && (self.controls_alpha - 1.0).abs() < 0.01
            && self.fade_target >= 1.0
        {
            return;
        }
        self.controls_visible = true;
        if self.animations_enabled {
            self.fade_from = self.controls_alpha;
            self.fade_target = 1.0;
            self.fade_start = Instant::now();
            unsafe {
                SetTimer(Some(self.main_hwnd), TIMER_FADE_TICK, 16, None);
            }
        } else {
            self.controls_alpha = 1.0;
            self.fade_target = 1.0;
        }
        let (_, vh) = get_client_size(self.video_hwnd);
        self.update_sub_scale(vh);
        self.render_overlay_now();
    }

    fn start_hide_controls(&mut self) {
        if self.more_open
            || self.hover_view_open
            || self.volume_open
            || self.seeking_drag
            || self.slider_drag.is_some()
        {
            return;
        }
        unsafe {
            let _ = KillTimer(Some(self.main_hwnd), TIMER_HIDE_CONTROLS);
        }
        self.update_cursor(self.is_empty_state());
        if self.animations_enabled {
            self.fade_from = self.controls_alpha;
            self.fade_target = 0.0;
            self.fade_start = Instant::now();
            unsafe {
                SetTimer(Some(self.main_hwnd), TIMER_FADE_TICK, 16, None);
            }
        } else {
            self.controls_alpha = 0.0;
            self.fade_target = 0.0;
            self.controls_visible = false;
            self.focused_control = None;
            let (_, vh) = get_client_size(self.video_hwnd);
            self.update_sub_scale(vh);
            self.render_overlay_now();
        }
    }

    fn reset_hide_timer(&self) {
        unsafe {
            SetTimer(
                Some(self.main_hwnd),
                TIMER_HIDE_CONTROLS,
                metrics::HIDE_DELAY_MS as u32,
                None,
            );
        }
    }

    fn show_toast(&mut self, msg: String, sticky: bool) {
        self.toast_text = Some(msg);
        self.toast_alpha = 1.0;
        self.toast_sticky = sticky;
        self.toast_fade_start = None;
        unsafe {
            let _ = KillTimer(Some(self.main_hwnd), TIMER_TOAST_FADE);
            if !sticky {
                SetTimer(
                    Some(self.main_hwnd),
                    TIMER_TOAST_FADE,
                    metrics::TOAST_MS as u32,
                    None,
                );
            }
        }
        self.render_overlay_now();
    }

    /// The video already plays from the saved place, so no answer means "continue".
    fn show_resume_ask(&mut self) {
        if self.resume_ask.is_none() || self.resume_ask_alpha > 0.0 {
            return;
        }
        self.resume_ask_alpha = 1.0;
        unsafe {
            SetTimer(
                Some(self.main_hwnd),
                TIMER_RESUME_ASK,
                metrics::RESUME_ASK_MS as u32,
                None,
            );
        }
        self.render_overlay_now();
    }

    fn close_resume_ask(&mut self) {
        unsafe {
            let _ = KillTimer(Some(self.main_hwnd), TIMER_RESUME_ASK);
        }
        self.resume_ask = None;
        self.resume_ask_alpha = 0.0;
        self.resume_ask_fade_start = None;
        // Otherwise Enter would still press a button that is gone.
        if matches!(
            self.focused_control,
            Some(ControlId::ResumeOk | ControlId::ResumeStartAgain)
        ) {
            self.focused_control = None;
        }
    }

    fn apply_popup_on_top(&self) {
        if !self.popup_mode {
            unsafe {
                let _ = SetWindowPos(
                    self.main_hwnd,
                    Some(HWND_NOTOPMOST),
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            return;
        }
        let topmost = match self.popup_on_top {
            PopupOnTop::Always => true,
            PopupOnTop::Never => false,
            PopupOnTop::WhilePlaying => !self.paused,
        };
        unsafe {
            let _ = SetWindowPos(
                self.main_hwnd,
                Some(if topmost {
                    HWND_TOPMOST
                } else {
                    HWND_NOTOPMOST
                }),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
    }

    fn save_current_resume(&mut self) {
        if self.eof_handled {
            return;
        }
        if let Some(ref p) = self.playing_path
            && self.duration_secs > 0.0
        {
            self.lib.mark_resume(p, self.time_secs, self.duration_secs);
            let _ = library::save_library(&self.lib.to_data());
            self.resume_dirty = false;
        }
    }

    fn persist_settings(&self) {
        let _ = library::save_settings(&self.settings);
    }

    fn open_paths(&mut self, paths: &[PathBuf]) {
        if paths.is_empty() {
            return;
        }
        if paths.len() == 1 {
            self.open_path(&paths[0], false);
            return;
        }
        // Multiple explicitly chosen files: show ONLY those files (LST-2).
        self.lib.open_file(&paths[0], false);
        let pid = self.lib.active_playlist_id.clone();
        self.lib.add_files(&pid, &paths[1..]);
        self.play_item_at(0, &paths[0]);
    }

    fn open_path(&mut self, path: &Path, from_playlist_click: bool) {
        if path.is_dir() {
            self.lib.open_folder(path);
            if let Some(first) = self
                .lib
                .active_playlist()
                .items
                .first()
                .map(|i| i.path.clone())
            {
                self.play_item_at(0, &first);
            } else {
                self.playing_path = None;
                self.error = None;
                self.render_all();
            }
            return;
        }

        if !from_playlist_click {
            self.lib.open_file(path, self.settings.auto_playlist);
        }
        let target_key = normalize_path_key(path);
        let idx = self
            .lib
            .active_playlist()
            .items
            .iter()
            .position(|it| normalize_path_key(&it.path) == target_key)
            .unwrap_or(0);
        self.play_item_at(idx, path);
    }

    fn play_item_at(&mut self, idx: usize, path: &Path) {
        self.save_current_resume();
        self.lib.set_current_index(Some(idx));
        self.audio_tracks.clear();
        self.sub_tracks.clear();
        self.file_loaded = false;
        self.applied_preferred_audio = false;
        self.subs_scan_done = false;
        self.pending_sidecar_subs.clear();
        self.eof_handled = false;
        self.time_secs = 0.0;
        self.seek_pending = 0.0;
        self.duration_secs = 0.0;
        self.paused = false;
        self.resume_dirty = false;
        self.error = None;
        self.close_resume_ask();
        self.playing_path = Some(path.to_path_buf());
        self.current_kind = detect_media_kind(path).unwrap_or(MediaKind::Video);
        self.cover_fade_start = None;
        self.cover_alpha = if self.animations_enabled && self.current_kind == MediaKind::Video {
            1.0
        } else {
            0.0
        };

        let title = display_name(path);
        let wide: Vec<u16> = title.encode_utf16().chain(std::iter::once(0)).collect();
        unsafe {
            let _ = SetWindowTextW(self.main_hwnd, PCWSTR(wide.as_ptr()));
        }

        if !path.exists() {
            self.error = Some((ErrorKind::Missing, title));
            self.cover_alpha = 0.0;
            if let Some(ref mpv) = self.mpv {
                mpv.stop();
            }
            self.render_all();
            return;
        }

        let resume = self.lib.resume_position(path);
        if let Some(ref mpv) = self.mpv {
            mpv.set_speed(self.settings.speed);
            mpv.set_volume(self.settings.volume);
            mpv.set_muted(self.settings.muted);
            mpv.set_video_light(self.settings.video_light);
            if !mpv.load_file(path, resume) {
                self.error = Some((ErrorKind::CannotPlay, title));
                self.cover_alpha = 0.0;
                self.render_all();
                return;
            }
            self.resume_ask = (resume > 1.0).then_some(resume);
        }

        // Non-blocking one-shot sidecar subtitle scan (LNG-4).
        let p_clone = path.to_path_buf();
        let tx = self.subs_tx.clone();
        let notify = self.main_hwnd.0 as usize;
        let cancel = self.cancel.clone();
        std::thread::spawn(move || {
            let found = find_sidecar_subtitles(&p_clone);
            if !found.is_empty() && !cancel.load(Ordering::Relaxed) {
                let _ = tx.send(SubtitleResult::Sidecars(p_clone, found));
                let _ = unsafe {
                    PostMessageW(
                        Some(HWND(notify as *mut _)),
                        WM_SUBS_FOUND,
                        WPARAM(0),
                        LPARAM(0),
                    )
                };
            }
        });

        self.apply_popup_on_top();
        self.render_all();
    }

    fn selected_pgs(&self) -> Option<(PathBuf, i64)> {
        let mpv = self.mpv.as_ref()?;
        let media = self.playing_path.as_ref()?;
        if !media.extension()?.eq_ignore_ascii_case("mkv")
            || mpv.get_prop_str("current-tracks/sub/codec")? != "hdmv_pgs_subtitle"
            || !lang_matches(&mpv.get_prop_str("current-tracks/sub/lang")?, "eng")
            || mpv.get_prop_str("current-tracks/sub/external").as_deref() == Some("yes")
        {
            return None;
        }
        let stream = mpv.get_prop_i64("current-tracks/sub/ff-index")?;
        Some((pgs::cache_path(media, stream)?, stream))
    }

    fn prepare_subtitles(&mut self, editing: bool) {
        let Some((output, stream)) = self.selected_pgs() else {
            return;
        };
        if output.is_file() {
            if let Some(mpv) = &self.mpv {
                mpv.command(&[
                    "sub-add",
                    &output.to_string_lossy(),
                    "select",
                    "English (OCR)",
                    "eng",
                ]);
            }
        } else if editing {
            if self.converting.is_some() {
                return;
            }
            let Some(media) = self.playing_path.clone() else {
                return;
            };
            self.converting = Some(output.clone());
            self.show_toast(self.s().sub_converting.to_string(), false);
            let tx = self.subs_tx.clone();
            let notify = self.main_hwnd.0 as usize;
            std::thread::spawn(move || {
                let _ = pgs::extract(&media, stream, &output);
                if tx.send(SubtitleResult::Converted(output)).is_ok() {
                    unsafe {
                        let _ = PostMessageW(
                            Some(HWND(notify as *mut _)),
                            WM_SUBS_FOUND,
                            WPARAM(0),
                            LPARAM(0),
                        );
                    }
                }
            });
        }
    }

    fn flush_pending_subs(&mut self) {
        if !self.file_loaded || self.pending_sidecar_subs.is_empty() {
            return;
        }
        let subs = std::mem::take(&mut self.pending_sidecar_subs);
        if let Some(ref mpv) = self.mpv {
            for sub in subs {
                mpv.add_sub_file(&sub, false);
            }
        }
    }

    fn queue_next_thumbnail(&mut self) {
        if !self.playback_started_for_thumbs
            || self.thumb_worker_busy
            || !self.panel_open
            || self.popup_mode
        {
            return;
        }
        let Some(dll) = self.mpv.as_ref().map(|m| m.dll_path().to_path_buf()) else {
            return;
        };
        let thumb_dir = library::thumbnails_dir();
        let candidate = self.lib.active_playlist().items.iter().find_map(|it| {
            if it.kind != MediaKind::Video {
                return None;
            }
            let hash = util::path_hash_hex(&it.path);
            let out = thumb_dir.join(format!("{hash}.png"));
            if out.is_file() || self.thumbs_queued.contains(&it.path) {
                return None;
            }
            Some((it.path.clone(), out))
        });
        let Some((media_path, out_png)) = candidate else {
            return;
        };
        self.thumbs_queued.insert(media_path.clone());
        self.thumb_worker_busy = true;
        let tx = self.thumb_tx.clone();
        let notify = self.main_hwnd.0 as usize;
        let cancel = self.cancel.clone();
        std::thread::spawn(move || {
            unsafe {
                let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST);
            }
            let _ = mpv::generate_thumbnail(&dll, &media_path, &out_png, &cancel);
            let _ = tx.send(media_path);
            if !cancel.load(Ordering::Relaxed) {
                let _ = unsafe {
                    PostMessageW(
                        Some(HWND(notify as *mut _)),
                        WM_THUMB_READY,
                        WPARAM(0),
                        LPARAM(0),
                    )
                };
            }
        });
    }

    fn request_dialog(&self, kind: Dialog) {
        unsafe {
            let _ = PostMessageW(
                Some(self.main_hwnd),
                WM_OPEN_DIALOG,
                WPARAM(kind as usize),
                LPARAM(0),
            );
        }
    }

    /// Adds files or one folder to the open playlist, and starts playing when nothing is.
    fn add_to_active(&mut self, paths: &[PathBuf]) {
        let pid = self.lib.active_playlist_id.clone();
        if paths[0].is_dir() {
            self.lib.add_folder_to(&pid, &paths[0]);
        } else {
            self.lib.add_files(&pid, paths);
        }
        let _ = library::save_library(&self.lib.to_data());
        if self.playing_path.is_none() {
            let items = &self.lib.active_playlist().items;
            let key = normalize_path_key(&paths[0]);
            let idx = items
                .iter()
                .position(|i| normalize_path_key(&i.path) == key)
                .unwrap_or(0);
            if let Some(path) = items.get(idx).map(|i| i.path.clone()) {
                self.play_item_at(idx, &path);
            }
        }
        self.queue_next_thumbnail();
        self.render_all();
    }

    fn play_next(&mut self) {
        if let Some(next) = self
            .lib
            .next_index(self.settings.shuffle, self.settings.repeat)
            && let Some(item) = self.lib.active_playlist().items.get(next).cloned()
        {
            self.play_item_at(next, &item.path);
        }
    }

    fn toggle_panel(&mut self) {
        self.more_open = false;
        self.hover_view_open = false;
        if self.panel_open {
            self.reset_panel();
            self.sync_child_windows();
            return;
        }
        self.panel_open = true;
        self.scroll_panel_to_current();
        self.queue_next_thumbnail();
        self.sync_child_windows();
    }

    fn reset_panel(&mut self) {
        self.panel_open = false;
        self.panel_hover = None;
        self.panel_picker_open = false;
        self.panel_add_open = false;
        self.panel_edit_mode = false;
    }

    fn handle_mpv_events(&mut self) {
        let events = match self.mpv.as_mut() {
            Some(m) => m.poll_events(),
            None => return,
        };
        let mut need_overlay = false;
        let mut need_panel = false;

        for ev in events {
            match ev {
                MpvEventKind::FileLoaded => {
                    self.error = None;
                    self.file_loaded = true;
                    self.eof_handled = false;
                    if let Some(ref mpv) = self.mpv {
                        let (audio, subs) = mpv.get_tracks();
                        self.audio_tracks = audio;
                        self.sub_tracks = subs;
                    }
                    self.flush_pending_subs();
                    self.prepare_subtitles(false);
                    if !self.applied_preferred_audio
                        && let Some(ref pref) = self.settings.preferred_audio_lang
                        && let Some(tr) = self
                            .audio_tracks
                            .iter()
                            .find(|t| t.lang.as_deref().is_some_and(|l| lang_matches(l, pref)))
                    {
                        let id = tr.id;
                        if let Some(ref mpv) = self.mpv {
                            mpv.set_audio_track(id);
                        }
                        self.applied_preferred_audio = true;
                    }
                    need_overlay = true;
                }
                MpvEventKind::TrackListChanged
                | MpvEventKind::AidChanged
                | MpvEventKind::SidChanged => {
                    if let Some(ref mpv) = self.mpv {
                        let (audio, subs) = mpv.get_tracks();
                        self.audio_tracks = audio;
                        self.sub_tracks = subs;
                    }
                    need_overlay = true;
                }
                MpvEventKind::TimePos(t) => {
                    let t = t.max(0.0);
                    if self.seek_pending == 0.0 && !self.seek_timer {
                        self.time_secs = t;
                    }
                    self.resume_dirty = true;
                    if t > 0.05 && !self.playback_started_for_thumbs {
                        self.playback_started_for_thumbs = true;
                        self.queue_next_thumbnail();
                    }
                    // A redraw per video frame starves WM_TIMER and input, so controls never hide.
                    if self.controls_visible
                        && self.last_time_draw.elapsed().as_millis() >= TIME_REDRAW_MS
                    {
                        self.last_time_draw = Instant::now();
                        need_overlay = true;
                    }
                }
                MpvEventKind::Duration(d) => {
                    if d > 0.0 {
                        self.duration_secs = d;
                        if let Some(ref p) = self.playing_path {
                            self.lib.set_item_duration(p, d as u64);
                            need_panel = true;
                        }
                        need_overlay = true;
                    }
                }
                MpvEventKind::Paused(p) => {
                    self.paused = p;
                    self.apply_popup_on_top();
                    need_overlay = true;
                }
                MpvEventKind::VideoDims(w, h) => {
                    self.video_w = w;
                    self.video_h = h;
                }
                MpvEventKind::EofReached(true) | MpvEventKind::EndOfFile => {
                    if self.eof_handled {
                        continue;
                    }
                    self.eof_handled = true;
                    if self.settings.repeat == RepeatMode::One {
                        self.eof_handled = false;
                        if let Some(ref mpv) = self.mpv {
                            mpv.seek_abs(0.0);
                            mpv.set_paused(false);
                        }
                    } else {
                        if let Some(ref p) = self.playing_path
                            && self.duration_secs > 0.0
                        {
                            self.lib
                                .mark_resume(p, self.duration_secs, self.duration_secs);
                            let _ = library::save_library(&self.lib.to_data());
                            self.resume_dirty = false;
                        }
                        if self.settings.play_next {
                            self.play_next();
                        }
                    }
                }
                MpvEventKind::PlaybackRestart => {
                    self.show_resume_ask();
                    if self.cover_alpha > 0.0 && self.cover_fade_start.is_none() {
                        self.cover_fade_start = Some(Instant::now());
                        unsafe {
                            SetTimer(Some(self.main_hwnd), TIMER_FADE_TICK, 16, None);
                        }
                    }
                }
                MpvEventKind::LoadError => {
                    self.cover_alpha = 0.0;
                    self.close_resume_ask();
                    if let Some(ref p) = self.playing_path {
                        let kind = if p.exists() {
                            ErrorKind::CannotPlay
                        } else {
                            ErrorKind::Missing
                        };
                        self.error = Some((kind, display_name(p)));
                        need_overlay = true;
                    }
                }
                MpvEventKind::StartFile
                | MpvEventKind::VideoReconfig
                | MpvEventKind::EofReached(false)
                | MpvEventKind::Shutdown => {}
            }
        }
        if need_overlay {
            self.render_overlay_now();
        }
        if need_panel && self.panel_open {
            self.render_panel_now();
        }
    }

    fn toggle_pause(&mut self) {
        if self.playing_path.is_none() {
            return;
        }
        let next = !self.paused;
        self.paused = next;
        if let Some(ref mpv) = self.mpv {
            mpv.set_paused(next);
        }
        self.apply_popup_on_top();
        self.render_overlay_now();
    }

    fn change_speed_step(&mut self, delta: f64) {
        let new_sp = step_speed(self.settings.speed, delta);
        self.settings.speed = new_sp;
        if (new_sp - 1.0).abs() > 0.01 {
            self.settings.last_non_one_speed = new_sp;
        }
        if let Some(ref mpv) = self.mpv {
            mpv.set_speed(new_sp);
        }
        self.persist_settings();
        self.show_toast(format_speed(new_sp), false);
    }

    fn toggle_z(&mut self) {
        let (sp, last) = toggle_z_speed(self.settings.speed, self.settings.last_non_one_speed);
        self.settings.speed = sp;
        self.settings.last_non_one_speed = last;
        if let Some(ref mpv) = self.mpv {
            mpv.set_speed(sp);
        }
        self.persist_settings();
        self.show_toast(format_speed(sp), false);
    }

    fn change_volume(&mut self, delta: i32) {
        let v = (self.settings.volume + delta).clamp(metrics::VOLUME_MIN, metrics::VOLUME_MAX);
        self.settings.volume = v;
        self.settings.muted = false;
        if let Some(ref mpv) = self.mpv {
            mpv.set_muted(false);
            mpv.set_volume(v);
        }
        self.persist_settings();
        self.show_toast(format_volume(v), false);
    }

    fn toggle_mute(&mut self) {
        self.settings.muted = !self.settings.muted;
        if let Some(ref mpv) = self.mpv {
            mpv.set_muted(self.settings.muted);
        }
        self.persist_settings();
        self.render_overlay_now();
    }

    fn seek_rel(&mut self, delta: f64) {
        if self.playing_path.is_none() {
            return;
        }
        let target = (self.time_secs + delta)
            .clamp(0.0, self.duration_secs.max(self.time_secs + delta.max(0.0)));
        self.time_secs = target;
        self.seek_pending += delta;
        // The first press moves at once; presses that follow quickly are joined.
        if !self.seek_timer {
            self.seek_timer = true;
            self.flush_seek();
            unsafe {
                SetTimer(Some(self.main_hwnd), TIMER_SEEK_FLUSH, SEEK_BATCH_MS, None);
            }
        }
        self.show_toast(format_time(target as u64), false);
    }

    fn flush_seek(&mut self) {
        let delta = std::mem::take(&mut self.seek_pending);
        if delta != 0.0
            && let Some(ref mpv) = self.mpv
        {
            mpv.seek_rel(delta);
        }
    }

    fn on_seek_timer(&mut self) {
        if self.seek_pending == 0.0 {
            self.seek_timer = false;
            unsafe {
                let _ = KillTimer(Some(self.main_hwnd), TIMER_SEEK_FLUSH);
            }
        }
        self.flush_seek();
    }

    fn apply_sub_style(&self) {
        if let Some(ref mpv) = self.mpv {
            mpv.set_sub_style(&self.settings);
        }
        let (_, vh) = get_client_size(self.video_hwnd);
        self.update_sub_scale(vh);
    }

    /// Moves the slider under the pointer: volume bar or a subtitle style row.
    fn drag_slider(&mut self, id: ControlId, x: f32, y: f32) {
        let Some(zone) = self.overlay_hits.iter().find(|z| z.id == id) else {
            return;
        };
        let s = self.scale();
        match id {
            ControlId::VolumeBar => {
                let btn = HitRect::new(zone.rect.x, zone.rect.y + zone.rect.h, zone.rect.w, 0.0);
                let (_, track) = ui_state::volume_bar(btn, s);
                let frac = ((track.y + track.h - y) / track.h).clamp(0.0, 1.0);
                self.settings.volume = (frac * metrics::VOLUME_MAX as f32).round() as i32;
                self.settings.muted = false;
                if let Some(ref mpv) = self.mpv {
                    mpv.set_muted(false);
                    mpv.set_volume(self.settings.volume);
                }
            }
            ControlId::StyleSlider(row) => {
                let Some((_, min, max)) = render::style_value(&self.settings, row) else {
                    return;
                };
                let track = ui_state::style_track(zone.rect, s);
                let frac = ((x - track.x) / track.w).clamp(0.0, 1.0);
                let value = min + (frac * (max - min) as f32).round() as i32;
                let st = &mut self.settings;
                match row {
                    0 => st.sub_size = value,
                    1 => st.sub_position = value,
                    3 => st.sub_opacity = value,
                    _ => st.sub_back_opacity = value,
                }
                self.apply_sub_style();
            }
            _ => return,
        }
        self.render_overlay_now();
    }

    fn start_fade_tick(&self) {
        unsafe {
            SetTimer(Some(self.main_hwnd), TIMER_FADE_TICK, 16, None);
        }
    }

    /// The volume bar opens on hover and closes shortly after the pointer leaves it.
    fn update_volume_bar(&mut self) {
        let over = matches!(
            self.hover_control,
            Some(ControlId::Volume) | Some(ControlId::VolumeBar)
        );
        if over && !self.more_open {
            self.volume_open = true;
            self.hover_view_open = false;
        } else if self.volume_open {
            unsafe {
                SetTimer(
                    Some(self.main_hwnd),
                    TIMER_VOLUME_CLOSE,
                    metrics::HOVER_CLOSE_MS as u32,
                    None,
                );
            }
        }
    }

    fn set_hover(&mut self, hit: Option<ControlId>) {
        self.hover_from = self.hover_control;
        self.hover_control = hit;
        self.hover_t = 1.0;
        if self.animations_enabled {
            self.hover_t = 0.0;
            self.hover_start = Some(Instant::now());
            self.start_fade_tick();
        }
    }

    fn cycle_audio_lang(&mut self) {
        if self.audio_tracks.is_empty() {
            return;
        }
        let cur = self
            .audio_tracks
            .iter()
            .position(|t| t.selected)
            .unwrap_or(0);
        let next = (cur + 1) % self.audio_tracks.len();
        let tr = self.audio_tracks[next].clone();
        if let Some(ref mpv) = self.mpv {
            mpv.set_audio_track(tr.id);
        }
        if let Some(l) = tr.lang.clone() {
            self.settings.preferred_audio_lang = Some(l);
            self.persist_settings();
        }
        self.show_toast(
            util::format_lang_label(tr.lang.as_deref(), tr.title.as_deref()),
            false,
        );
    }

    fn cycle_subtitle(&mut self) {
        if self.sub_tracks.is_empty() {
            return;
        }
        let cur = self.sub_tracks.iter().position(|t| t.selected);
        let next = match cur {
            None => Some(0),
            Some(i) if i + 1 < self.sub_tracks.len() => Some(i + 1),
            Some(_) => None,
        };
        match next {
            Some(i) => {
                let tr = self.sub_tracks[i].clone();
                if let Some(ref mpv) = self.mpv {
                    mpv.set_sub_track(Some(tr.id));
                }
                self.show_toast(
                    util::format_lang_label(tr.lang.as_deref(), tr.title.as_deref()),
                    false,
                );
            }
            None => {
                if let Some(ref mpv) = self.mpv {
                    mpv.set_sub_track(None);
                }
                self.show_toast(self.s().off.to_string(), false);
            }
        }
    }

    /// Picture shape for this run of the app. Each start is Fit again, so a new film is never distorted.
    fn set_picture_mode(&mut self, idx: usize) {
        self.picture_mode = idx;
        if let Some(ref mpv) = self.mpv {
            mpv.set_picture(contracts::PICTURE_MODES[idx]);
        }
        self.show_toast(picture_label(self.s(), idx).to_string(), false);
    }

    fn cycle_light(&mut self) {
        let next = if self.settings.video_light >= metrics::LIGHT_MAX {
            metrics::LIGHT_MIN
        } else {
            self.settings.video_light + metrics::LIGHT_MENU_STEP
        };
        self.set_light(next);
    }

    fn set_light(&mut self, light: i32) {
        let light = light.clamp(metrics::LIGHT_MIN, metrics::LIGHT_MAX);
        self.settings.video_light = light;
        if let Some(ref mpv) = self.mpv {
            mpv.set_video_light(light);
        }
        self.persist_settings();
        self.show_toast(format_light(light), false);
    }

    fn toggle_fullscreen(&mut self) {
        if self.popup_mode {
            return;
        }
        unsafe {
            if !self.fullscreen {
                self.saved_placement = Some(normal_placement(self.main_hwnd));
                let mon = MonitorFromWindow(self.main_hwnd, MONITOR_DEFAULTTONEAREST);
                let mut mi = MONITORINFO {
                    cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                    ..Default::default()
                };
                let _ = GetMonitorInfoW(mon, &mut mi);
                SetWindowLongPtrW(
                    self.main_hwnd,
                    GWL_STYLE,
                    (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN).0 as isize,
                );
                let r = mi.rcMonitor;
                let _ = SetWindowPos(
                    self.main_hwnd,
                    Some(HWND_TOP),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_SHOWWINDOW,
                );
                self.fullscreen = true;
            } else {
                self.restore_main_frame(HWND_TOP);
                self.fullscreen = false;
            }
        }
        self.sync_child_windows();
    }

    fn restore_main_frame(&mut self, z: HWND) {
        unsafe {
            SetWindowLongPtrW(
                self.main_hwnd,
                GWL_STYLE,
                (WS_OVERLAPPEDWINDOW | WS_VISIBLE | WS_CLIPCHILDREN).0 as isize,
            );
            if let Some(wp) = self.saved_placement.take() {
                let _ = SetWindowPlacement(self.main_hwnd, &wp);
            }
            let _ = SetWindowPos(
                self.main_hwnd,
                Some(z),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_FRAMECHANGED,
            );
        }
    }

    fn enter_popup(&mut self) {
        if self.popup_mode {
            return;
        }
        if self.fullscreen {
            self.toggle_fullscreen();
        }
        self.saved_placement = Some(normal_placement(self.main_hwnd));
        self.more_open = false;
        self.hover_view_open = false;
        self.reset_panel();
        self.popup_mode = true;
        self.popup_on_top = PopupOnTop::WhilePlaying;

        let s = self.scale();
        let rect = if let Some(saved) = self
            .settings
            .popup_rect
            .as_ref()
            .filter(|r| is_usable_rect(r))
        {
            let min_w = (metrics::POPUP_MIN_W as f32 * s).round() as i32;
            let (pw, ph) =
                aspect_locked_size(saved.width, saved.height, self.video_aspect(), min_w, false);
            (saved.x, saved.y, pw, ph)
        } else {
            let mon = unsafe { MonitorFromWindow(self.main_hwnd, MONITOR_DEFAULTTONEAREST) };
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            unsafe {
                let _ = GetMonitorInfoW(mon, &mut mi);
            }
            let pw = (metrics::POPUP_DEFAULT_W as f32 * s).round() as i32;
            let ph = ((pw as f64) / self.video_aspect()).round() as i32;
            let m = (metrics::POPUP_DEFAULT_MARGIN as f32 * s).round() as i32;
            let wa = mi.rcWork;
            (wa.right - pw - m, wa.bottom - ph - m, pw, ph)
        };

        unsafe {
            SetWindowLongPtrW(
                self.main_hwnd,
                GWL_STYLE,
                (WS_POPUP | WS_VISIBLE | WS_CLIPCHILDREN).0 as isize,
            );
            let _ = SetWindowPos(
                self.main_hwnd,
                Some(if self.paused {
                    HWND_NOTOPMOST
                } else {
                    HWND_TOPMOST
                }),
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                SWP_SHOWWINDOW,
            );
        }
        self.controls_visible = false;
        self.controls_alpha = 0.0;
        self.fade_target = 0.0;
        self.sync_child_windows();
    }

    fn exit_popup(&mut self) {
        if !self.popup_mode {
            return;
        }
        self.settings.popup_rect = Some(to_window_rect(
            normal_placement(self.main_hwnd).rcNormalPosition,
        ));
        self.persist_settings();
        self.reset_panel();
        self.popup_mode = false;
        self.restore_main_frame(HWND_NOTOPMOST);
        self.sync_child_windows();
    }

    fn post_syscommand(&self, cmd: u32) {
        unsafe {
            let _ = PostMessageW(
                Some(self.main_hwnd),
                WM_SYSCOMMAND,
                WPARAM(cmd as usize),
                LPARAM(0),
            );
        }
    }

    fn handle_control_click(&mut self, id: ControlId, click_x: f32, from_mouse: bool) {
        match id {
            ControlId::SeekBar => {
                if !from_mouse {
                    return;
                }
                if let Some(zone) = self
                    .overlay_hits
                    .iter()
                    .find(|z| z.id == ControlId::SeekBar)
                {
                    let frac =
                        ((click_x - zone.rect.x) / zone.rect.w.max(1.0)).clamp(0.0, 1.0) as f64;
                    if self.duration_secs > 0.0 {
                        let t = frac * self.duration_secs;
                        self.time_secs = t;
                        if let Some(ref mpv) = self.mpv {
                            mpv.seek_abs_exact(t);
                        }
                    }
                    self.seeking_drag = true;
                    unsafe {
                        let _ = SetCapture(self.overlay_hwnd);
                    }
                    self.render_overlay_now();
                }
            }
            ControlId::ResumeOk => {
                self.close_resume_ask();
                self.render_overlay_now();
            }
            ControlId::ResumeStartAgain => {
                self.close_resume_ask();
                self.seek_pending = 0.0;
                self.time_secs = 0.0;
                if let Some(ref mpv) = self.mpv {
                    mpv.seek_abs_exact(0.0);
                }
                self.render_overlay_now();
            }
            ControlId::PlayPause => self.toggle_pause(),
            ControlId::Next => self.play_next(),
            ControlId::Volume => self.toggle_mute(),
            ControlId::Playlist => self.toggle_panel(),
            ControlId::Popup => {
                if self.popup_mode {
                    self.popup_on_top = self.popup_on_top.next();
                    self.apply_popup_on_top();
                    self.show_toast(
                        popup_mode_label(self.s(), self.popup_on_top).to_string(),
                        false,
                    );
                } else {
                    self.enter_popup();
                }
            }
            ControlId::PopupWindow => self.exit_popup(),
            ControlId::PopupClose | ControlId::WinClose => unsafe {
                let _ = PostMessageW(Some(self.main_hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
            },
            ControlId::More => {
                self.hover_view_open = false;
                self.volume_open = false;
                self.more_open = !self.more_open;
                self.more_page = MorePage::Root;
                self.more_scroll = 0.0;
                self.render_overlay_now();
                let (_, vh) = get_client_size(self.video_hwnd);
                self.update_sub_scale(vh);
            }
            ControlId::Fullscreen => self.toggle_fullscreen(),
            ControlId::EmptyAddFolder => self.request_dialog(Dialog::OpenFolder),
            ControlId::EmptySelectFiles => self.request_dialog(Dialog::AddFiles),
            ControlId::WinMinimize => self.post_syscommand(SC_MINIMIZE),
            ControlId::WinMaximize => {
                let zoomed = unsafe { IsZoomed(self.main_hwnd) }.as_bool();
                self.post_syscommand(if zoomed { SC_RESTORE } else { SC_MAXIMIZE });
            }
            ControlId::MoreBack => {
                self.more_page = if self.more_page == MorePage::SubStyle {
                    self.persist_settings();
                    MorePage::Subtitles
                } else {
                    MorePage::Root
                };
                self.more_scroll = 0.0;
                self.render_overlay_now();
                let (_, vh) = get_client_size(self.video_hwnd);
                self.update_sub_scale(vh);
            }
            ControlId::VolumeBar | ControlId::StyleSlider(_) => {}
            ControlId::StyleColor(row, i) => {
                if row == 2 {
                    self.settings.sub_color = i as i32;
                } else {
                    self.settings.sub_back_color = i as i32;
                }
                self.persist_settings();
                self.apply_sub_style();
                self.render_overlay_now();
            }
            ControlId::MoreRow(idx) => {
                self.more_page = match idx {
                    0 => MorePage::Speed,
                    1 => MorePage::Audio,
                    2 => MorePage::VideoLight,
                    3 => MorePage::Picture,
                    4 => MorePage::Subtitles,
                    5 => MorePage::Shuffle,
                    6 => MorePage::Repeat,
                    _ => MorePage::PlayNext,
                };
                self.more_scroll = 0.0;
                self.render_overlay_now();
            }
            ControlId::MoreChoice(idx) => {
                if self.more_page == MorePage::Subtitles && idx == self.sub_tracks.len() + 2 {
                    self.more_page = MorePage::SubStyle;
                    self.prepare_subtitles(true);
                    self.more_scroll = 0.0;
                    self.render_overlay_now();
                    self.apply_sub_style();
                    return;
                }
                match self.more_page {
                    MorePage::Speed => {
                        let sp = metrics::SPEED_MIN + idx as f64 * metrics::SPEED_STEP;
                        self.settings.speed = sp;
                        if (sp - 1.0).abs() > 0.01 {
                            self.settings.last_non_one_speed = sp;
                        }
                        if let Some(ref mpv) = self.mpv {
                            mpv.set_speed(sp);
                        }
                        self.persist_settings();
                    }
                    MorePage::Audio => {
                        if let Some(tr) = self.audio_tracks.get(idx).cloned() {
                            if let Some(ref mpv) = self.mpv {
                                mpv.set_audio_track(tr.id);
                            }
                            if let Some(l) = tr.lang {
                                self.settings.preferred_audio_lang = Some(l);
                                self.persist_settings();
                            }
                        }
                    }
                    MorePage::VideoLight => {
                        let light = metrics::LIGHT_MIN + idx as i32 * metrics::LIGHT_MENU_STEP;
                        self.settings.video_light = light;
                        if let Some(ref mpv) = self.mpv {
                            mpv.set_video_light(light);
                        }
                        self.persist_settings();
                    }
                    MorePage::Picture => self.set_picture_mode(idx),
                    MorePage::Subtitles => {
                        if idx == 0 {
                            if let Some(ref mpv) = self.mpv {
                                mpv.set_sub_track(None);
                            }
                        } else if idx <= self.sub_tracks.len() {
                            let id = self.sub_tracks[idx - 1].id;
                            if let Some(ref mpv) = self.mpv {
                                mpv.set_sub_track(Some(id));
                            }
                        } else {
                            self.request_dialog(Dialog::AddSubtitle);
                        }
                    }
                    MorePage::Shuffle => {
                        self.settings.shuffle = idx == 1;
                        self.persist_settings();
                    }
                    MorePage::Repeat => {
                        self.settings.repeat = match idx {
                            1 => RepeatMode::One,
                            2 => RepeatMode::All,
                            _ => RepeatMode::Off,
                        };
                        self.persist_settings();
                    }
                    MorePage::PlayNext => {
                        self.settings.play_next = idx == 0;
                        self.persist_settings();
                    }
                    MorePage::Root | MorePage::SubStyle => {}
                }
                self.more_page = MorePage::Root;
                self.more_scroll = 0.0;
                self.render_overlay_now();
            }
            ControlId::HoverItem(idx) => {
                if let Some(item) = self.lib.active_playlist().items.get(idx).cloned() {
                    self.hover_view_open = false;
                    self.play_item_at(idx, &item.path);
                }
            }
        }
    }

    fn handle_panel_click(&mut self, id: PanelHit) {
        match id {
            PanelHit::ClosePanel => {
                self.reset_panel();
                self.sync_child_windows();
            }
            PanelHit::TitleDropdown => {
                self.panel_add_open = false;
                self.panel_picker_open = !self.panel_picker_open;
                self.panel_picker_scroll = 0.0;
                self.render_panel_now();
            }
            PanelHit::PickerItem(idx) => {
                self.panel_picker_open = false;
                self.panel_edit_mode = false;
                self.panel_scroll = 0.0;
                let id = if idx == 0 {
                    self.lib.now_playing.id.clone()
                } else {
                    self.lib
                        .user_playlists
                        .get(idx - 1)
                        .map(|p| p.id.clone())
                        .unwrap_or_else(|| self.lib.now_playing.id.clone())
                };
                self.lib.set_active_playlist(&id, None);
                if let Some(ref mut ps) = self.panel_surf {
                    ps.clear_thumbs();
                }
                self.queue_next_thumbnail();
                self.render_panel_now();
                self.render_overlay_now();
            }
            PanelHit::ItemPlay(idx) => {
                if let Some(item) = self.lib.active_playlist().items.get(idx).cloned() {
                    self.play_item_at(idx, &item.path);
                    // In the pop-up the list lies over the video.
                    if self.popup_mode {
                        self.reset_panel();
                        self.sync_child_windows();
                    }
                }
            }
            PanelHit::ItemMoveUp(idx) => {
                let pid = self.lib.active_playlist_id.clone();
                if self.lib.move_item_up(&pid, idx) {
                    let _ = library::save_library(&self.lib.to_data());
                    self.render_panel_now();
                }
            }
            PanelHit::ItemRemove(idx) => {
                let pid = self.lib.active_playlist_id.clone();
                if self.lib.remove_item(&pid, idx) {
                    let _ = library::save_library(&self.lib.to_data());
                    self.render_panel_now();
                }
            }
            PanelHit::AddButton => {
                self.panel_picker_open = false;
                self.panel_add_open = !self.panel_add_open;
                self.render_panel_now();
            }
            PanelHit::AddSelectFiles | PanelHit::AddFolder => {
                self.panel_add_open = false;
                self.render_panel_now();
                self.request_dialog(if id == PanelHit::AddFolder {
                    Dialog::AddFolder
                } else {
                    Dialog::AddFiles
                });
            }
            PanelHit::AddNewPlaylist => {
                self.panel_add_open = false;
                let id = self.lib.create_playlist(self.s().default_playlist_prefix);
                let _ = library::save_library(&self.lib.to_data());
                self.lib.set_active_playlist(&id, None);
                self.panel_edit_name = self.lib.active_playlist().name.clone();
                self.panel_edit_mode = true;
                self.panel_scroll = 0.0;
                unsafe {
                    let _ = SetFocus(Some(self.main_hwnd));
                }
                self.render_panel_now();
            }
            PanelHit::AutoSwitch => {
                self.settings.auto_playlist = !self.settings.auto_playlist;
                self.persist_settings();
                self.lib.set_auto_playlist(self.settings.auto_playlist);
                self.panel_scroll = 0.0;
                self.render_panel_now();
            }
            PanelHit::EditDone => {
                if self.panel_edit_mode {
                    let pid = self.lib.active_playlist_id.clone();
                    let name = self.panel_edit_name.trim().to_string();
                    if !name.is_empty() {
                        self.lib.rename_playlist(&pid, &name);
                        let _ = library::save_library(&self.lib.to_data());
                    }
                    self.panel_edit_mode = false;
                } else {
                    self.panel_edit_name = self.lib.active_playlist().name.clone();
                    self.panel_edit_mode = true;
                    unsafe {
                        let _ = SetFocus(Some(self.main_hwnd));
                    }
                }
                self.render_panel_now();
            }
            PanelHit::NameField => unsafe {
                let _ = SetFocus(Some(self.main_hwnd));
            },
        }
    }

    fn tab_focus_next(&mut self) {
        self.show_controls();
        let (vw, _) = get_client_size(self.video_hwnd);
        let narrow = (vw as f32 / self.scale()) < metrics::NARROW_HIDE_NEXT_W;
        let mut order: Vec<ControlId> = if self.popup_mode {
            vec![
                ControlId::SeekBar,
                ControlId::PlayPause,
                ControlId::Playlist,
                ControlId::Popup,
                ControlId::PopupWindow,
                ControlId::PopupClose,
            ]
        } else if narrow {
            vec![
                ControlId::SeekBar,
                ControlId::PlayPause,
                ControlId::Volume,
                ControlId::Playlist,
                ControlId::Popup,
                ControlId::More,
                ControlId::Fullscreen,
                ControlId::WinMinimize,
                ControlId::WinMaximize,
                ControlId::WinClose,
            ]
        } else {
            vec![
                ControlId::SeekBar,
                ControlId::PlayPause,
                ControlId::Next,
                ControlId::Volume,
                ControlId::Playlist,
                ControlId::Popup,
                ControlId::More,
                ControlId::Fullscreen,
                ControlId::WinMinimize,
                ControlId::WinMaximize,
                ControlId::WinClose,
            ]
        };
        if self.resume_ask_alpha > 0.0 {
            order.splice(0..0, [ControlId::ResumeOk, ControlId::ResumeStartAgain]);
        }
        let next = match self.focused_control {
            None => order[0],
            Some(cur) => {
                let idx = order.iter().position(|c| *c == cur).unwrap_or(0);
                order[(idx + 1) % order.len()]
            }
        };
        self.focused_control = Some(next);
        self.render_overlay_now();
    }

    fn handle_key_down(&mut self, vk: u32, lparam: LPARAM) -> bool {
        let is_repeat = (lparam.0 & (1 << 30)) != 0;

        // If editing playlist name, swallow all playback shortcuts (including Alt!).
        if self.panel_edit_mode {
            if vk == VK_RETURN.0 as u32 {
                self.handle_panel_click(PanelHit::EditDone);
                return true;
            }
            if vk == VK_ESCAPE.0 as u32 {
                self.panel_edit_mode = false;
                self.render_panel_now();
                return true;
            }
            if vk == 0x08 {
                self.panel_edit_name.pop();
                self.render_panel_now();
                return true;
            }
            return true;
        }

        // Alt hold speed (DESIGN.md §12)
        if vk == VK_MENU.0 as u32 {
            if !is_repeat && !self.alt_held {
                self.alt_held = true;
                self.alt_pre_speed = self.settings.speed;
                let hold_sp = if (self.settings.last_non_one_speed - 1.0).abs() > 0.01 {
                    self.settings.last_non_one_speed
                } else {
                    2.0
                };
                self.settings.speed = hold_sp;
                if let Some(ref mpv) = self.mpv {
                    mpv.set_speed(hold_sp);
                }
                self.show_toast(format_speed(hold_sp), true);
            }
            return true;
        }

        if self.alt_held {
            self.release_alt_speed();
            if vk == VK_TAB.0 as u32 || vk == VK_F4.0 as u32 {
                return false;
            }
        }

        let ctrl = unsafe { GetKeyState(VK_CONTROL.0 as i32) } < 0;
        let shift = unsafe { GetKeyState(VK_SHIFT.0 as i32) } < 0;

        if ctrl && vk == b'O' as u32 {
            self.request_dialog(if shift {
                Dialog::OpenFolder
            } else {
                Dialog::OpenFiles
            });
            return true;
        }

        match vk {
            x if x == VK_SPACE.0 as u32 || x == b'K' as u32 => self.toggle_pause(),
            x if x == b'C' as u32 => self.change_speed_step(metrics::SPEED_STEP),
            x if x == b'X' as u32 => self.change_speed_step(-metrics::SPEED_STEP),
            x if x == b'Z' as u32 => self.toggle_z(),
            x if x == VK_LEFT.0 as u32 => self.seek_rel(-metrics::SEEK_STEP_SECS),
            x if x == VK_RIGHT.0 as u32 => self.seek_rel(metrics::SEEK_STEP_SECS),
            x if x == VK_UP.0 as u32 => self.change_volume(metrics::VOLUME_STEP),
            x if x == VK_DOWN.0 as u32 => self.change_volume(-metrics::VOLUME_STEP),
            x if x == b'M' as u32 => self.toggle_mute(),
            x if x == b'A' as u32 => self.cycle_audio_lang(),
            x if x == b'S' as u32 => self.cycle_subtitle(),
            x if x == b'B' as u32 => self.cycle_light(),
            x if x == b'9' as u32 => {
                self.set_light(self.settings.video_light + metrics::LIGHT_STEP)
            }
            x if x == b'0' as u32 => {
                self.set_light(self.settings.video_light - metrics::LIGHT_STEP)
            }
            x if x == b'R' as u32 => {
                self.set_picture_mode((self.picture_mode + 1) % contracts::PICTURE_MODES.len())
            }
            x if x == b'N' as u32 => self.play_next(),
            x if x == b'P' as u32 => {
                if self.popup_mode {
                    self.exit_popup();
                } else {
                    self.enter_popup();
                }
            }
            x if x == b'L' as u32 => self.toggle_panel(),
            x if x == b'F' as u32 => self.toggle_fullscreen(),
            x if x == VK_TAB.0 as u32 => self.tab_focus_next(),
            x if x == VK_RETURN.0 as u32 => {
                if let Some(fid) = self.focused_control {
                    self.handle_control_click(fid, 0.0, false);
                }
            }
            x if x == VK_ESCAPE.0 as u32 => {
                if self.more_open {
                    self.more_open = false;
                    self.render_overlay_now();
                    let (_, vh) = get_client_size(self.video_hwnd);
                    self.update_sub_scale(vh);
                } else if self.panel_picker_open || self.panel_add_open {
                    self.panel_picker_open = false;
                    self.panel_add_open = false;
                    self.render_panel_now();
                } else if self.panel_open {
                    self.panel_open = false;
                    self.panel_edit_mode = false;
                    self.sync_child_windows();
                } else if self.fullscreen {
                    self.toggle_fullscreen();
                } else if !is_repeat {
                    // Holding Esc to leave full screen must not also close the player.
                    self.handle_control_click(ControlId::WinClose, 0.0, false);
                }
            }
            _ => return false,
        }
        true
    }

    fn release_alt_speed(&mut self) {
        if !self.alt_held {
            return;
        }
        self.alt_held = false;
        let restore = self.alt_pre_speed;
        self.settings.speed = restore;
        if let Some(ref mpv) = self.mpv {
            mpv.set_speed(restore);
        }
        self.toast_sticky = false;
        self.toast_text = None;
        self.toast_alpha = 0.0;
        self.toast_fade_start = None;
        unsafe {
            let _ = KillTimer(Some(self.main_hwnd), TIMER_TOAST_FADE);
        }
        self.render_overlay_now();
    }
}

unsafe extern "system" fn video_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let parent = unsafe { GetParent(hwnd) }.ok();
    match msg {
        WM_NCHITTEST => {
            if parent.is_some() {
                let (x, y) = screen_xy(lparam);
                if read_app(|a| a.resize_edge(x, y, false).is_some() || a.in_title_strip(y))
                    == Some(true)
                {
                    return LRESULT(HTTRANSPARENT as isize);
                }
            }
        }
        WM_SETCURSOR => {
            let show = read_app(|a| a.controls_visible || a.more_open || a.hover_view_open)
                .unwrap_or(true);
            set_cursor_visible(show);
            return LRESULT(1);
        }
        WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP => {
            if let Some(p) = parent {
                if msg == WM_LBUTTONDOWN {
                    let is_popup = read_app(|a| a.popup_mode).unwrap_or(false);
                    if is_popup {
                        begin_popup_drag(p);
                        return LRESULT(0);
                    }
                }
                let _ =
                    unsafe { PostMessageW(Some(p), WM_VIDEO_MOUSE, WPARAM(msg as usize), lparam) };
            }
        }
        WM_LBUTTONDBLCLK => {
            if let Some(p) = parent {
                let _ = unsafe { PostMessageW(Some(p), WM_VIDEO_DBLCLK, wparam, lparam) };
            }
        }
        WM_MOUSEWHEEL => {
            if let Some(p) = parent {
                let _ = unsafe { PostMessageW(Some(p), WM_VIDEO_WHEEL, wparam, lparam) };
            }
        }
        WM_MOUSELEAVE_MSG => {
            if let Some(p) = parent {
                let _ = unsafe { PostMessageW(Some(p), WM_VIDEO_LEAVE, wparam, lparam) };
            }
        }
        WM_DROPFILES_MSG => {
            handle_drop_hdrop(HDROP(wparam.0 as *mut _));
            return LRESULT(0);
        }
        _ => {}
    }
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

unsafe extern "system" fn overlay_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => {
            let (x, y) = screen_xy(lparam);
            let mut pt = POINT { x, y };
            unsafe {
                let _ = ScreenToClient(hwnd, &mut pt);
            }
            let passes = read_app(|a| {
                let over_control = a
                    .overlay_hits
                    .iter()
                    .any(|z| z.rect.contains(pt.x as f32, pt.y as f32));
                a.resize_edge(x, y, over_control).is_some()
                    || (a.in_title_strip(y) && !over_control)
            });
            if passes == Some(true) {
                return LRESULT(HTTRANSPARENT as isize);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_SETCURSOR => {
            let show = read_app(|a| {
                a.controls_visible || a.more_open || a.hover_view_open || a.is_empty_state()
            })
            .unwrap_or(true);
            set_cursor_visible(show);
            return LRESULT(1);
        }
        WM_MOUSEMOVE => {
            let (mx, my) = mouse_xy(lparam);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    if !app.tracking_overlay_mouse {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: hwnd,
                            dwHoverTime: 0,
                        };
                        unsafe {
                            let _ = TrackMouseEvent(&mut tme);
                        }
                        app.tracking_overlay_mouse = true;
                    }
                    app.on_pointer_move();
                    if app.seeking_drag
                        && let Some(zone) =
                            app.overlay_hits.iter().find(|z| z.id == ControlId::SeekBar)
                    {
                        let frac =
                            ((mx - zone.rect.x) / zone.rect.w.max(1.0)).clamp(0.0, 1.0) as f64;
                        if app.duration_secs > 0.0 {
                            let t = frac * app.duration_secs;
                            app.time_secs = t;
                            if let Some(ref mpv) = app.mpv {
                                mpv.seek_abs(t);
                            }
                        }
                        app.render_overlay_now();
                        return;
                    }
                    if let Some(id) = app.slider_drag {
                        app.drag_slider(id, mx, my);
                        return;
                    }
                    let hit = app
                        .overlay_hits
                        .iter()
                        .rev()
                        .find(|z| z.rect.contains(mx, my))
                        .map(|z| z.id);
                    if hit != app.hover_control {
                        app.set_hover(hit);
                        app.update_volume_bar();
                        if matches!(
                            hit,
                            Some(ControlId::Playlist) | Some(ControlId::HoverItem(_))
                        ) {
                            unsafe {
                                let _ = KillTimer(Some(app.main_hwnd), TIMER_HOVER_CLOSE);
                            }
                            if hit == Some(ControlId::Playlist)
                                && !app.panel_open
                                && !app.more_open
                                && !app.popup_mode
                            {
                                unsafe {
                                    SetTimer(
                                        Some(app.main_hwnd),
                                        TIMER_HOVER_OPEN,
                                        metrics::HOVER_OPEN_MS as u32,
                                        None,
                                    );
                                }
                            }
                        } else if app.hover_view_open {
                            unsafe {
                                SetTimer(
                                    Some(app.main_hwnd),
                                    TIMER_HOVER_CLOSE,
                                    metrics::HOVER_CLOSE_MS as u32,
                                    None,
                                );
                            }
                        }
                        app.render_overlay_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSELEAVE_MSG => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.tracking_overlay_mouse = false;
                    if app.hover_control.is_some() {
                        app.set_hover(None);
                        app.update_volume_bar();
                        app.render_overlay_now();
                    }
                    if app.hover_view_open {
                        unsafe {
                            SetTimer(
                                Some(app.main_hwnd),
                                TIMER_HOVER_CLOSE,
                                metrics::HOVER_CLOSE_MS as u32,
                                None,
                            );
                        }
                    }
                    if !cursor_inside_window(app.main_hwnd) {
                        app.start_hide_controls();
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (mx, my) = mouse_xy(lparam);
            // The overlay never takes activation itself. Without this, the app behind stays active,
            // so clicking it does not raise it over a pop-up that is no longer on top.
            if let Some(main) = read_app(|a| a.main_hwnd) {
                unsafe {
                    let _ = SetForegroundWindow(main);
                }
            }
            let mut start_drag_main = None;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    let hit = app
                        .overlay_hits
                        .iter()
                        .rev()
                        .find(|z| z.rect.contains(mx, my))
                        .map(|z| z.id);
                    if let Some(id @ (ControlId::VolumeBar | ControlId::StyleSlider(_))) = hit {
                        app.slider_drag = Some(id);
                        unsafe {
                            let _ = SetCapture(hwnd);
                        }
                        app.drag_slider(id, mx, my);
                    } else if let Some(id) = hit {
                        app.handle_control_click(id, mx, true);
                    } else if app.more_open {
                        app.more_open = false;
                        app.render_overlay_now();
                        let (_, vh) = get_client_size(app.video_hwnd);
                        app.update_sub_scale(vh);
                    } else if app.popup_mode {
                        start_drag_main = Some(app.main_hwnd);
                    }
                }
            });
            if let Some(main) = start_drag_main {
                begin_popup_drag(main);
            }
            LRESULT(0)
        }
        WM_LBUTTONUP => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                    && (app.seeking_drag || app.slider_drag.is_some())
                {
                    app.seeking_drag = false;
                    if app.slider_drag.take().is_some() {
                        app.persist_settings();
                        app.update_volume_bar();
                    }
                    unsafe {
                        let _ = ReleaseCapture();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = wheel_delta(wparam);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    if app.more_open {
                        app.more_scroll = (app.more_scroll - (delta as f32) * 0.4)
                            .clamp(0.0, app.more_max_scroll);
                        app.render_overlay_now();
                    } else if delta > 0 {
                        app.change_volume(metrics::VOLUME_STEP);
                    } else if delta < 0 {
                        app.change_volume(-metrics::VOLUME_STEP);
                    }
                }
            });
            LRESULT(0)
        }
        WM_DROPFILES_MSG => {
            handle_drop_hdrop(HDROP(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let mut handled = false;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    handled = app.handle_key_down(wparam.0 as u32, lparam);
                }
            });
            if handled {
                LRESULT(0)
            } else {
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if wparam.0 as u32 == VK_MENU.0 as u32 {
                APP.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.release_alt_speed();
                    }
                });
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn panel_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_NCHITTEST => {
            let (x, y) = screen_xy(lparam);
            let mut pt = POINT { x, y };
            unsafe {
                let _ = ScreenToClient(hwnd, &mut pt);
            }
            let passes = read_app(|a| {
                let over_control = a
                    .panel_hits
                    .iter()
                    .any(|z| z.rect.contains(pt.x as f32, pt.y as f32));
                a.resize_edge(x, y, over_control).is_some()
            });
            if passes == Some(true) {
                return LRESULT(HTTRANSPARENT as isize);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_PAINT => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.render_panel_now();
                }
            });
            unsafe {
                let _ = ValidateRect(Some(hwnd), None);
            }
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let (mx, my) = mouse_xy(lparam);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    let hit = app
                        .panel_hits
                        .iter()
                        .rev()
                        .find(|z| z.rect.contains(mx, my))
                        .map(|z| z.id);
                    if hit != app.panel_hover {
                        app.panel_hover = hit;
                        app.render_panel_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let (mx, my) = mouse_xy(lparam);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    let hit = app
                        .panel_hits
                        .iter()
                        .rev()
                        .find(|z| z.rect.contains(mx, my))
                        .map(|z| z.id);
                    if let Some(id) = hit {
                        app.handle_panel_click(id);
                    } else if app.panel_picker_open || app.panel_add_open {
                        app.panel_picker_open = false;
                        app.panel_add_open = false;
                        app.render_panel_now();
                    }
                }
            });
            LRESULT(0)
        }
        WM_MOUSEWHEEL => {
            let delta = wheel_delta(wparam);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    if app.panel_picker_open {
                        let count = app.lib.user_playlists.len() + 1;
                        let (_, ph) = get_client_size(hwnd);
                        let max = picker_max_scroll(count, ph as f32, app.scale());
                        app.panel_picker_scroll =
                            (app.panel_picker_scroll - (delta as f32) * 0.5).clamp(0.0, max);
                    } else {
                        app.panel_scroll = (app.panel_scroll - (delta as f32) * 0.5)
                            .clamp(0.0, app.panel_max_scroll);
                    }
                    app.render_panel_now();
                }
            });
            LRESULT(0)
        }
        WM_DROPFILES_MSG => {
            handle_drop_hdrop(HDROP(wparam.0 as *mut _));
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

unsafe extern "system" fn main_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_MOVE => {
            APP.with(|cell| {
                if let Ok(guard) = cell.try_borrow()
                    && let Some(app) = guard.as_ref()
                {
                    app.reposition_overlay();
                }
            });
            LRESULT(0)
        }
        WM_SIZE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    let is_min = wparam.0 == SIZE_MINIMIZED;
                    app.minimized = is_min;
                    if is_min {
                        unsafe {
                            let _ = ShowWindow(app.overlay_hwnd, SW_HIDE);
                            let _ = KillTimer(Some(app.main_hwnd), TIMER_FADE_TICK);
                        }
                        // The fade clock stopped, so the sheet must not wait for it.
                        app.cover_alpha = 0.0;
                        app.cover_fade_start = None;
                    } else {
                        app.sync_child_windows();
                    }
                }
            });
            LRESULT(0)
        }
        WM_SETTINGCHANGE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.animations_enabled = check_animations_enabled();
                }
            });
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let mmi = lparam.0 as *mut MINMAXINFO;
            if !mmi.is_null() {
                let (min_w, min_h) = read_app(|a| {
                    let s = a.scale();
                    if a.popup_mode {
                        let mw = (metrics::POPUP_MIN_W as f32 * s).round() as i32;
                        let mh = ((mw as f64) / a.video_aspect()).round().max(100.0) as i32;
                        (mw, mh)
                    } else {
                        (
                            (metrics::MIN_WINDOW_W as f32 * s) as i32,
                            (metrics::MIN_WINDOW_H as f32 * s) as i32,
                        )
                    }
                })
                .unwrap_or((metrics::MIN_WINDOW_W, metrics::MIN_WINDOW_H));
                unsafe {
                    (*mmi).ptMinTrackSize.x = min_w;
                    (*mmi).ptMinTrackSize.y = min_h;
                }
            }
            LRESULT(0)
        }
        WM_SIZING => {
            APP.with(|cell| {
                if let Ok(guard) = cell.try_borrow()
                    && let Some(app) = guard.as_ref()
                    && app.popup_mode
                {
                    let r = unsafe { &mut *(lparam.0 as *mut RECT) };
                    let edge = wparam.0;
                    let by_height = edge == WMSZ_TOP || edge == WMSZ_BOTTOM;
                    let min_w = (metrics::POPUP_MIN_W as f32 * app.scale()).round() as i32;
                    let (nw, nh) = aspect_locked_size(
                        r.right - r.left,
                        r.bottom - r.top,
                        app.video_aspect(),
                        min_w,
                        by_height,
                    );
                    if edge == WMSZ_LEFT || edge == 4 || edge == 7 {
                        r.left = r.right - nw;
                    } else {
                        r.right = r.left + nw;
                    }
                    if edge == WMSZ_TOP || edge == 4 || edge == 5 {
                        r.top = r.bottom - nh;
                    } else {
                        r.bottom = r.top + nh;
                    }
                }
            });
            LRESULT(1)
        }
        WM_NCHITTEST => {
            let (x, y) = screen_xy(lparam);
            if let Some(edge) = read_app(|a| a.resize_edge(x, y, false)).flatten() {
                return LRESULT(edge as isize);
            }
            let def = unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
            if def.0 != HTCLIENT as isize {
                return def;
            }
            if read_app(|a| a.popup_mode || a.in_title_strip(y)) == Some(true) {
                return LRESULT(HTCAPTION as isize);
            }
            def
        }
        WM_DPICHANGED => {
            let new_dpi = (wparam.0 & 0xFFFF) as u32;
            let suggested = lparam.0 as *const RECT;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.dpi = new_dpi.max(96);
                    if !suggested.is_null() {
                        let r = unsafe { *suggested };
                        unsafe {
                            let _ = SetWindowPos(
                                hwnd,
                                None,
                                r.left,
                                r.top,
                                r.right - r.left,
                                r.bottom - r.top,
                                SWP_NOZORDER | SWP_NOACTIVATE,
                            );
                        }
                    }
                    app.sync_child_windows();
                }
            });
            LRESULT(0)
        }
        // Keep the invisible resize borders and shadow, but give the title bar area to the video.
        WM_NCCALCSIZE
            if unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32 & WS_CAPTION.0
                == WS_CAPTION.0 =>
        {
            // SAFETY: for both wparam values lparam starts with the proposed window RECT.
            let top = unsafe { (*(lparam.0 as *const RECT)).top };
            let res = unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) };
            let inset = if unsafe { IsZoomed(hwnd) }.as_bool() {
                // A maximised window hangs over the screen edge by its border.
                let dpi = unsafe { GetDpiForWindow(hwnd) };
                unsafe {
                    GetSystemMetricsForDpi(SM_CYSIZEFRAME, dpi)
                        + GetSystemMetricsForDpi(SM_CXPADDEDBORDER, dpi)
                }
            } else {
                0
            };
            unsafe {
                (*(lparam.0 as *mut RECT)).top = top + inset;
            }
            res
        }
        WM_NCMOUSEMOVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.on_pointer_move();
                }
            });
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_SETCURSOR
            if (lparam.0 & 0xFFFF) as u32 == HTCAPTION
                && read_app(|a| a.controls_visible) == Some(false) =>
        {
            set_cursor_visible(false);
            LRESULT(1)
        }
        WM_OPEN_DIALOG => {
            if let Some(kind) = DIALOGS.get(wparam.0) {
                run_dialog(hwnd, *kind);
            }
            LRESULT(0)
        }
        WM_MPV_WAKEUP => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.handle_mpv_events();
                }
            });
            LRESULT(0)
        }
        WM_SUBS_FOUND => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    while let Ok(result) = app.subs_rx.try_recv() {
                        match result {
                            SubtitleResult::Sidecars(media_path, found)
                                if app.playing_path.as_ref() == Some(&media_path)
                                    && !app.subs_scan_done =>
                            {
                                app.subs_scan_done = true;
                                app.pending_sidecar_subs = found;
                                app.flush_pending_subs();
                            }
                            SubtitleResult::Converted(output) => {
                                app.converting = None;
                                if app.selected_pgs().is_some_and(|(path, _)| path == output) {
                                    if output.is_file() {
                                        app.prepare_subtitles(false);
                                    } else {
                                        app.show_toast(app.s().sub_failed.to_string(), false);
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_THUMB_READY => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    while app.thumb_rx.try_recv().is_ok() {}
                    app.thumb_worker_busy = false;
                    if let Some(ref mut ps) = app.panel_surf {
                        ps.clear_missing_thumbs();
                    }
                    if app.panel_open {
                        app.render_panel_now();
                    }
                    app.queue_next_thumbnail();
                }
            });
            LRESULT(0)
        }
        WM_VIDEO_MOUSE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    if !app.tracking_video_mouse {
                        let mut tme = TRACKMOUSEEVENT {
                            cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                            dwFlags: TME_LEAVE,
                            hwndTrack: app.video_hwnd,
                            dwHoverTime: 0,
                        };
                        unsafe {
                            let _ = TrackMouseEvent(&mut tme);
                        }
                        app.tracking_video_mouse = true;
                    }
                    if wparam.0 as u32 == WM_LBUTTONDOWN && (app.more_open || app.hover_view_open) {
                        app.more_open = false;
                        app.hover_view_open = false;
                        app.render_overlay_now();
                        let (_, vh) = get_client_size(app.video_hwnd);
                        app.update_sub_scale(vh);
                    }
                    if wparam.0 as u32 == WM_MOUSEMOVE {
                        app.on_pointer_move();
                    } else {
                        app.show_controls();
                    }
                }
            });
            LRESULT(0)
        }
        WM_VIDEO_DBLCLK => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.toggle_fullscreen();
                }
            });
            LRESULT(0)
        }
        WM_VIDEO_WHEEL => {
            let delta = wheel_delta(wparam);
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    if delta > 0 {
                        app.change_volume(metrics::VOLUME_STEP);
                    } else if delta < 0 {
                        app.change_volume(-metrics::VOLUME_STEP);
                    }
                }
            });
            LRESULT(0)
        }
        WM_VIDEO_LEAVE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.tracking_video_mouse = false;
                    // Moving from video onto an overlay button triggers video WM_MOUSELEAVE; ignore it if still inside window.
                    if !cursor_inside_window(app.main_hwnd)
                        && !app.more_open
                        && !app.hover_view_open
                        && !app.seeking_drag
                        && app.slider_drag.is_none()
                    {
                        app.start_hide_controls();
                    }
                }
            });
            LRESULT(0)
        }
        WM_TIMER => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    match wparam.0 {
                        // Keeps ticking while a menu blocks hiding, so they hide after it closes.
                        TIMER_HIDE_CONTROLS => app.start_hide_controls(),
                        TIMER_SEEK_FLUSH => app.on_seek_timer(),
                        TIMER_FADE_TICK => {
                            let mut keep = false;
                            if app.fade_target != app.controls_alpha {
                                let elapsed = app.fade_start.elapsed().as_millis() as f32;
                                let t = (elapsed / metrics::FADE_MS as f32).clamp(0.0, 1.0);
                                let eased = 1.0 - (1.0 - t).powi(3);
                                app.controls_alpha =
                                    app.fade_from + (app.fade_target - app.fade_from) * eased;
                                if t >= 1.0 {
                                    app.controls_alpha = app.fade_target;
                                    if app.fade_target <= 0.01 {
                                        app.controls_visible = false;
                                        app.controls_alpha = 0.0;
                                        app.focused_control = None;
                                    }
                                    let (_, vh) = get_client_size(app.video_hwnd);
                                    app.update_sub_scale(vh);
                                } else {
                                    keep = true;
                                }
                            }
                            if let Some(start) = app.hover_start {
                                let t = start.elapsed().as_millis() as f32
                                    / metrics::HOVER_FADE_MS as f32;
                                app.hover_t = t.min(1.0);
                                if t >= 1.0 {
                                    app.hover_start = None;
                                } else {
                                    keep = true;
                                }
                            }
                            if let Some(start) = app.cover_fade_start {
                                let t = start.elapsed().as_millis() as f32
                                    / metrics::OPEN_FADE_MS as f32;
                                // Ease out: most of the picture is there at once.
                                app.cover_alpha = (1.0 - t).max(0.0).powi(2);
                                if t >= 1.0 {
                                    app.cover_fade_start = None;
                                } else {
                                    keep = true;
                                }
                            }
                            if let Some(t_start) = app.toast_fade_start {
                                let t = (t_start.elapsed().as_millis() as f32
                                    / metrics::FADE_MS as f32)
                                    .clamp(0.0, 1.0);
                                app.toast_alpha = 1.0 - t;
                                if t >= 1.0 {
                                    app.toast_text = None;
                                    app.toast_alpha = 0.0;
                                    app.toast_fade_start = None;
                                } else {
                                    keep = true;
                                }
                            }
                            if let Some(start) = app.resume_ask_fade_start {
                                let t =
                                    start.elapsed().as_millis() as f32 / metrics::FADE_MS as f32;
                                app.resume_ask_alpha = 1.0 - t.min(1.0);
                                if t >= 1.0 {
                                    app.close_resume_ask();
                                } else {
                                    keep = true;
                                }
                            }
                            if !keep {
                                unsafe {
                                    let _ = KillTimer(Some(hwnd), TIMER_FADE_TICK);
                                }
                            }
                            app.render_overlay_now();
                        }
                        TIMER_HOVER_OPEN => {
                            unsafe {
                                let _ = KillTimer(Some(hwnd), TIMER_HOVER_OPEN);
                            }
                            if app.hover_control == Some(ControlId::Playlist)
                                && !app.panel_open
                                && !app.more_open
                            {
                                app.hover_view_open = true;
                                app.render_overlay_now();
                            }
                        }
                        TIMER_HOVER_CLOSE => {
                            unsafe {
                                let _ = KillTimer(Some(hwnd), TIMER_HOVER_CLOSE);
                            }
                            if !matches!(
                                app.hover_control,
                                Some(ControlId::HoverItem(_)) | Some(ControlId::Playlist)
                            ) {
                                app.hover_view_open = false;
                                app.render_overlay_now();
                            }
                        }
                        TIMER_VOLUME_CLOSE => {
                            unsafe {
                                let _ = KillTimer(Some(hwnd), TIMER_VOLUME_CLOSE);
                            }
                            let over = matches!(
                                app.hover_control,
                                Some(ControlId::Volume) | Some(ControlId::VolumeBar)
                            );
                            if !over && app.slider_drag.is_none() {
                                app.volume_open = false;
                                app.render_overlay_now();
                            }
                        }
                        // Waits one more round while the pointer or the Tab key is on a button.
                        TIMER_RESUME_ASK => {
                            let busy = [app.hover_control, app.focused_control]
                                .into_iter()
                                .flatten()
                                .any(|id| {
                                    matches!(id, ControlId::ResumeOk | ControlId::ResumeStartAgain)
                                });
                            if !busy {
                                unsafe {
                                    let _ = KillTimer(Some(hwnd), TIMER_RESUME_ASK);
                                }
                                if app.animations_enabled && !app.minimized {
                                    app.resume_ask_fade_start = Some(Instant::now());
                                    app.start_fade_tick();
                                } else {
                                    app.close_resume_ask();
                                    app.render_overlay_now();
                                }
                            }
                        }
                        TIMER_TOAST_FADE => {
                            unsafe {
                                let _ = KillTimer(Some(hwnd), TIMER_TOAST_FADE);
                            }
                            if !app.toast_sticky {
                                if app.animations_enabled {
                                    app.toast_fade_start = Some(Instant::now());
                                    unsafe {
                                        SetTimer(Some(hwnd), TIMER_FADE_TICK, 16, None);
                                    }
                                } else {
                                    app.toast_text = None;
                                    app.toast_alpha = 0.0;
                                    app.render_overlay_now();
                                }
                            }
                        }
                        TIMER_SAVE_RESUME => {
                            if !app.paused && app.resume_dirty {
                                app.save_current_resume();
                            }
                        }
                        _ => {}
                    }
                }
            });
            LRESULT(0)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let mut handled = false;
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    handled = app.handle_key_down(wparam.0 as u32, lparam);
                }
            });
            if handled {
                LRESULT(0)
            } else {
                unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
            }
        }
        WM_KEYUP | WM_SYSKEYUP => {
            if wparam.0 as u32 == VK_MENU.0 as u32 {
                APP.with(|cell| {
                    if let Ok(mut guard) = cell.try_borrow_mut()
                        && let Some(app) = guard.as_mut()
                    {
                        app.release_alt_speed();
                    }
                });
                return LRESULT(0);
            }
            unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_CHAR => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                    && app.panel_edit_mode
                {
                    let code = wparam.0 as u16;
                    if (0xD800..=0xDBFF).contains(&code) {
                        app.pending_high_surrogate = Some(code);
                    } else if (0xDC00..=0xDFFF).contains(&code) {
                        if let Some(hi) = app.pending_high_surrogate.take() {
                            let cp =
                                0x10000 + (((hi as u32 - 0xD800) << 10) | (code as u32 - 0xDC00));
                            if let Some(ch) = char::from_u32(cp) {
                                app.panel_edit_name.push(ch);
                                app.render_panel_now();
                            }
                        }
                    } else {
                        app.pending_high_surrogate = None;
                        if let Some(ch) = char::from_u32(code as u32)
                            && !ch.is_control()
                        {
                            app.panel_edit_name.push(ch);
                            app.render_panel_now();
                        }
                    }
                }
            });
            LRESULT(0)
        }
        WM_KILLFOCUS => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.release_alt_speed();
                }
            });
            LRESULT(0)
        }
        WM_DROPFILES_MSG => {
            handle_drop_hdrop(HDROP(wparam.0 as *mut _));
            LRESULT(0)
        }
        WM_CLOSE => {
            APP.with(|cell| {
                if let Ok(mut guard) = cell.try_borrow_mut()
                    && let Some(app) = guard.as_mut()
                {
                    app.cancel.store(true, Ordering::Relaxed);
                    app.flush_seek();
                    app.save_current_resume();
                    // Not GetWindowRect: a minimised window reports an off-screen place.
                    let now = normal_placement(hwnd);
                    if app.popup_mode {
                        app.settings.popup_rect = Some(to_window_rect(now.rcNormalPosition));
                    }
                    let main = app.saved_placement.unwrap_or(now);
                    app.settings.main_rect = Some(to_window_rect(main.rcNormalPosition));
                    app.settings.main_maximized = main.showCmd == SW_SHOWMAXIMIZED.0 as u32
                        || (main.showCmd == SW_SHOWMINIMIZED.0 as u32
                            && main.flags.contains(WPF_RESTORETOMAXIMIZED));
                    app.persist_settings();
                    if let Some(ref mut mpv) = app.mpv {
                        mpv.shutdown();
                    }
                    app.mpv.take();
                }
            });
            // DestroyWindow uninitialises COM on this thread, so release COM objects before it.
            drop(APP.with(|cell| cell.try_borrow_mut().ok().and_then(|mut g| g.take())));
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe {
                PostQuitMessage(0);
            }
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn register_class(hinst: HINSTANCE, name: PCWSTR, proc_fn: WNDPROC, bg: HBRUSH, dblclk: bool) {
    let style = if dblclk {
        windows::Win32::UI::WindowsAndMessaging::CS_DBLCLKS
    } else {
        Default::default()
    };
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style,
        lpfnWndProc: proc_fn,
        hInstance: hinst,
        hCursor: unsafe { LoadCursorW(None, IDC_ARROW).unwrap_or_default() },
        hIcon: unsafe {
            LoadIconW(Some(hinst), PCWSTR(APP_ICON_ID as *const u16)).unwrap_or_default()
        },
        hbrBackground: bg,
        lpszClassName: name,
        ..Default::default()
    };
    unsafe {
        RegisterClassExW(&wc);
    }
}

fn main() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
    mpv::preload();
    if std::env::args_os().len() > 1 {
        mpv::preload_audio();
    }
    // No loading cursor: a new thread starts with the hourglass, and Windows shows its own start
    // cursor until the app has waited for a message once.
    set_cursor_visible(true);
    unsafe {
        let timer = SetTimer(None, 0, 1, None);
        let _ = GetMessageW(&mut MSG::default(), None, 0, 0);
        let _ = KillTimer(None, timer);
    }

    let hinst: HINSTANCE = unsafe { GetModuleHandleW(None).unwrap_or_default().into() };
    let black_brush = unsafe { CreateSolidBrush(COLORREF(0x000000)) };
    let panel_brush = unsafe { CreateSolidBrush(COLORREF(0x161616)) };

    register_class(
        hinst,
        w!("VPlayerMain"),
        Some(main_wnd_proc),
        black_brush,
        false,
    );
    register_class(
        hinst,
        w!("VPlayerVideo"),
        Some(video_wnd_proc),
        black_brush,
        true,
    );
    register_class(
        hinst,
        w!("VPlayerOverlay"),
        Some(overlay_wnd_proc),
        HBRUSH(ptr::null_mut()),
        false,
    );
    register_class(
        hinst,
        w!("VPlayerPanel"),
        Some(panel_wnd_proc),
        panel_brush,
        false,
    );

    let settings = library::load_settings();
    let lang = settings
        .language_override
        .unwrap_or_else(detect_windows_language);
    let mut lib = Library::from_data(library::load_library());
    lib.now_playing.name = strings(lang).now_playing.to_string();

    let saved_rect = settings.main_rect.as_ref().filter(|r| is_usable_rect(r));
    let start_maximized =
        settings.main_maximized || (settings.main_rect.is_some() && saved_rect.is_none());
    let (win_x, win_y, win_w, win_h) = if let Some(mr) = saved_rect {
        (
            mr.x,
            mr.y,
            mr.width.max(metrics::MIN_WINDOW_W),
            mr.height.max(metrics::MIN_WINDOW_H),
        )
    } else {
        let mut r = RECT {
            left: 0,
            top: 0,
            right: 1280,
            bottom: 720,
        };
        unsafe {
            let _ = AdjustWindowRectExForDpi(
                &mut r,
                WS_OVERLAPPEDWINDOW,
                false,
                Default::default(),
                96,
            );
        }
        (100, 80, r.right - r.left, r.bottom)
    };

    let main_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            w!("VPlayerMain"),
            w!("Sun Player"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            win_x,
            win_y,
            win_w,
            win_h,
            None,
            None,
            Some(hinst),
            None,
        )
    }
    .expect("create main window");

    // Windows 11 draws a grey line around every window and cuts its corners round. The picture
    // should reach the edge, and a square corner is easier to grab.
    // Older Windows rejects both attributes, which is harmless.
    let no_border = DWMWA_COLOR_NONE;
    unsafe {
        let _ = DwmSetWindowAttribute(
            main_hwnd,
            DWMWA_BORDER_COLOR,
            (&no_border as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        let square = DWMWCP_DONOTROUND;
        let _ = DwmSetWindowAttribute(
            main_hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&square as *const DWM_WINDOW_CORNER_PREFERENCE).cast(),
            std::mem::size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        );
    }

    let (cw, ch) = get_client_size(main_hwnd);
    let video_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            w!("VPlayerVideo"),
            w!(""),
            WS_CHILD | WS_VISIBLE | WS_CLIPSIBLINGS,
            0,
            0,
            cw,
            ch,
            Some(main_hwnd),
            None,
            Some(hinst),
            None,
        )
    }
    .expect("create video window");

    let panel_hwnd = unsafe {
        CreateWindowExW(
            Default::default(),
            w!("VPlayerPanel"),
            w!(""),
            WS_CHILD | WS_CLIPSIBLINGS,
            cw - 240,
            0,
            240,
            ch,
            Some(main_hwnd),
            None,
            Some(hinst),
            None,
        )
    }
    .expect("create panel window");

    let overlay_hwnd = unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
            w!("VPlayerOverlay"),
            w!(""),
            WS_POPUP,
            0,
            0,
            cw,
            ch,
            Some(main_hwnd),
            None,
            Some(hinst),
            None,
        )
    }
    .expect("create overlay window");

    // Accept drag-and-drop on every surface (PLY-6).
    unsafe {
        DragAcceptFiles(main_hwnd, true);
        DragAcceptFiles(video_hwnd, true);
        DragAcceptFiles(panel_hwnd, true);
        DragAcceptFiles(overlay_hwnd, true);
        // Show and size main_hwnd + video_hwnd BEFORE initializing libmpv so vo=gpu-next gets valid dimensions!
        let _ = ShowWindow(
            main_hwnd,
            if start_maximized {
                SW_SHOWMAXIMIZED
            } else {
                SW_SHOW
            },
        );
        let _ = UpdateWindow(main_hwnd);
    }
    // A maximised start has just made the window bigger. mpv copies the size of the video window
    // when it starts and misses a change during its start, so give it the final size now.
    let (cw, ch) = get_client_size(main_hwnd);
    unsafe {
        let _ = SetWindowPos(
            video_hwnd,
            None,
            0,
            0,
            cw,
            ch,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }

    // mpv first: it opens its video output on its own thread while Direct2D starts here.
    let mpv = MpvPlayer::new(video_hwnd, main_hwnd).ok();
    let d2d = D2DContext::new().expect("init Direct2D");
    let overlay_surf = LayeredSurface::new(&d2d.factory, cw, ch).expect("init layered surface");
    let (subs_tx, subs_rx) = mpsc::channel();
    let (thumb_tx, thumb_rx) = mpsc::channel();
    let dpi = unsafe { GetDpiForWindow(main_hwnd) }.max(96);

    let app = App {
        main_hwnd,
        video_hwnd,
        overlay_hwnd,
        panel_hwnd,
        d2d,
        overlay_surf,
        panel_surf: None,
        mpv,
        lib,
        settings,
        lang,
        dpi,
        minimized: false,
        playing_path: None,
        current_kind: MediaKind::Video,
        paused: true,
        time_secs: 0.0,
        last_time_draw: Instant::now(),
        duration_secs: 0.0,
        video_w: 0,
        video_h: 0,
        audio_tracks: Vec::new(),
        sub_tracks: Vec::new(),
        file_loaded: false,
        applied_preferred_audio: false,
        subs_scan_done: false,
        pending_sidecar_subs: Vec::new(),
        eof_handled: false,
        playback_started_for_thumbs: false,
        resume_dirty: false,
        error: None,
        controls_visible: false,
        controls_alpha: 0.0,
        fade_target: 0.0,
        fade_start: Instant::now(),
        fade_from: 0.0,
        toast_text: None,
        toast_alpha: 0.0,
        toast_sticky: false,
        toast_fade_start: None,
        resume_ask: None,
        resume_ask_alpha: 0.0,
        resume_ask_fade_start: None,
        hover_control: None,
        hover_from: None,
        hover_t: 1.0,
        hover_start: None,
        volume_open: false,
        slider_drag: None,
        focused_control: None,
        seeking_drag: false,
        seek_pending: 0.0,
        seek_timer: false,
        picture_mode: 0,
        cover_alpha: 0.0,
        cover_fade_start: None,
        more_open: false,
        more_page: MorePage::Root,
        more_scroll: 0.0,
        more_max_scroll: 0.0,
        more_menu_rect: None,
        hover_view_open: false,
        panel_open: false,
        panel_picker_open: false,
        panel_picker_scroll: 0.0,
        panel_add_open: false,
        panel_edit_mode: false,
        panel_edit_name: String::new(),
        panel_scroll: 0.0,
        panel_max_scroll: 0.0,
        panel_hover: None,
        popup_mode: false,
        popup_on_top: PopupOnTop::WhilePlaying,
        fullscreen: false,
        saved_placement: None,
        alt_held: false,
        alt_pre_speed: 1.0,
        overlay_hits: Vec::new(),
        panel_hits: Vec::new(),
        cancel: Arc::new(AtomicBool::new(false)),
        converting: None,
        subs_tx,
        subs_rx,
        thumb_tx,
        thumb_rx,
        thumbs_queued: HashSet::new(),
        thumb_worker_busy: false,
        animations_enabled: check_animations_enabled(),
        tracking_video_mouse: false,
        tracking_overlay_mouse: false,
        last_pointer: cursor_pos(),
        pending_high_surrogate: None,
    };

    APP.with(|cell| *cell.borrow_mut() = Some(app));

    unsafe {
        SetTimer(Some(main_hwnd), TIMER_SAVE_RESUME, 5000, None);
    }

    let cli_args: Vec<PathBuf> = std::env::args().skip(1).map(PathBuf::from).collect();
    APP.with(|cell| {
        if let Ok(mut guard) = cell.try_borrow_mut()
            && let Some(app) = guard.as_mut()
        {
            // Known before the first draw, or the empty screen flashes before the video.
            app.playing_path = cli_args.first().cloned();
            // First WM_SIZE (maximised start) runs before APP exists, so sync here.
            app.sync_child_windows();
            app.apply_sub_style();
            if !cli_args.is_empty() {
                app.open_paths(&cli_args);
            }
        }
    });

    let mut msg = MSG::default();
    unsafe {
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    APP.with(|cell| {
        cell.borrow_mut().take();
    });
}
