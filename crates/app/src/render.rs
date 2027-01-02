use crate::d2d::{D2DContext, HAlign, PanelSurface, hex_color, rect_f};
use crate::icons::draw_icon;
use crate::ui_state::{
    ControlId, HitRect, HitZone, MainLayout, MorePage, PanelHit, PopupLayout, ResumeAskLayout,
    panel_row_h, style_track, volume_bar,
};
use contracts::{
    ErrorKind, IconId, Language, MediaKind, Playlist, PopupOnTop, Settings, TrackInfo, colors,
    metrics,
};
use std::path::Path;
use text::{Strings, on_off_label, picture_label, popup_mode_label, repeat_label};
use util::{format_lang_label, format_light, format_speed, format_time, snap_px};
use windows::Foundation::Numerics::{Matrix3x2, Vector2 as D2D_POINT_2F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ANTIALIAS_MODE_PER_PRIMITIVE, D2D1_BITMAP_INTERPOLATION_MODE_LINEAR, D2D1_ELLIPSE,
    D2D1_LAYER_PARAMETERS1, D2D1_ROUNDED_RECT, ID2D1DeviceContext, ID2D1RenderTarget,
    ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::IDWriteTextFormat;
use windows::core::Interface;

pub struct RenderState<'a> {
    pub lang: Language,
    pub s: &'a Strings,
    pub scale: f32,
    pub settings: &'a Settings,
    pub popup_mode: bool,
    pub popup_on_top: PopupOnTop,
    pub fullscreen: bool,
    pub maximized: bool,
    pub paused: bool,
    pub time_secs: f64,
    pub duration_secs: f64,
    pub is_music: bool,
    pub song_title: &'a str,
    pub controls_visible: bool,
    pub controls_alpha: f32,
    pub hover_control: Option<ControlId>,
    /// The control the pointer left, and how far the hover fade has come (0..=1).
    pub hover_from: Option<ControlId>,
    pub hover_t: f32,
    pub volume_open: bool,
    pub focused_control: Option<ControlId>,
    pub more_open: bool,
    pub more_page: MorePage,
    pub more_scroll: f32,
    pub hover_view_open: bool,
    pub panel_open: bool,
    pub toast_text: Option<&'a str>,
    pub toast_alpha: f32,
    /// Where the file continued, while the question is on screen.
    pub resume_ask: Option<f64>,
    pub resume_ask_alpha: f32,
    pub error: Option<(ErrorKind, &'a str)>,
    pub empty_state: bool,
    pub cover_alpha: f32,
    pub picture_mode: usize,
    pub audio_tracks: &'a [TrackInfo],
    pub sub_tracks: &'a [TrackInfo],
    pub hover_playlist: Option<&'a Playlist>,
    pub current_index: Option<usize>,
}

pub struct PanelRenderState<'a> {
    pub lang: Language,
    pub s: &'a Strings,
    pub scale: f32,
    pub auto_playlist: bool,
    pub playlists: Vec<&'a Playlist>,
    pub active_idx: usize,
    pub current_index: Option<usize>,
    pub picker_open: bool,
    pub picker_scroll: f32,
    /// In the pop-up: names only, without images and footer.
    pub compact: bool,
    pub add_menu_open: bool,
    pub edit_mode: bool,
    pub edit_name: &'a str,
    pub scroll_y: f32,
    pub hover_hit: Option<PanelHit>,
    pub thumb_dir: &'a Path,
    pub progress_fn: &'a dyn Fn(&Path) -> Option<f32>,
    pub playing_path: Option<&'a Path>,
}

fn intersect_rect(a: HitRect, clip: HitRect) -> Option<HitRect> {
    let x1 = a.x.max(clip.x);
    let y1 = a.y.max(clip.y);
    let x2 = (a.x + a.w).min(clip.x + clip.w);
    let y2 = (a.y + a.h).min(clip.y + clip.h);
    if x2 > x1 && y2 > y1 {
        Some(HitRect::new(x1, y1, x2 - x1, y2 - y1))
    } else {
        None
    }
}

fn fill_rounded(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    r: HitRect,
    rad: f32,
    hex: u32,
    alpha: f32,
) {
    let rr = D2D1_ROUNDED_RECT {
        rect: rect_f(r.x, r.y, r.w, r.h),
        radiusX: rad,
        radiusY: rad,
    };
    unsafe {
        brush.SetColor(&hex_color(hex, alpha));
        rt.FillRoundedRectangle(&rr, brush);
    }
}

fn draw_rounded_outline(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    r: HitRect,
    rad: f32,
    hex: u32,
    alpha: f32,
    stroke_w: f32,
) {
    let rr = D2D1_ROUNDED_RECT {
        rect: rect_f(r.x, r.y, r.w, r.h),
        radiusX: rad,
        radiusY: rad,
    };
    unsafe {
        brush.SetColor(&hex_color(hex, alpha));
        rt.DrawRoundedRectangle(&rr, brush, stroke_w, None);
    }
}

fn fill_rect(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    r: HitRect,
    hex: u32,
    alpha: f32,
) {
    unsafe {
        brush.SetColor(&hex_color(hex, alpha));
        rt.FillRectangle(&rect_f(r.x, r.y, r.w, r.h), brush);
    }
}

fn draw_focus_ring(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    r: HitRect,
    rad: f32,
    s: f32,
) {
    let inset = 1.0 * s;
    let inner = HitRect::new(
        r.x + inset,
        r.y + inset,
        (r.w - inset * 2.0).max(1.0),
        (r.h - inset * 2.0).max(1.0),
    );
    draw_rounded_outline(
        rt,
        brush,
        inner,
        (rad - inset).max(0.0),
        colors::WHITE,
        1.0,
        (2.0 * s).max(1.0),
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_seekbar(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    x1: f32,
    x2: f32,
    cy: f32,
    progress: f64,
    s: f32,
    alpha: f32,
    focused: bool,
) {
    let cy = snap_px(cy);
    let track_h = (metrics::SEEKBAR_H * s).max(2.0);
    let rad = track_h * 0.5;
    let track_w = (x2 - x1).max(1.0);
    let prog = progress.clamp(0.0, 1.0) as f32;
    let fill_w = track_w * prog;
    let edge_w = (1.0 * s).max(1.0);

    let edge_rect = HitRect::new(
        x1 - edge_w,
        cy - track_h * 0.5 - edge_w,
        track_w + edge_w * 2.0,
        track_h + edge_w * 2.0,
    );
    fill_rounded(
        rt,
        brush,
        edge_rect,
        rad + edge_w,
        colors::BLACK,
        colors::EDGE_ALPHA * alpha,
    );
    fill_rounded(
        rt,
        brush,
        HitRect::new(x1, cy - track_h * 0.5, track_w, track_h),
        rad,
        colors::TRACK,
        alpha,
    );
    if fill_w > 0.5 {
        fill_rounded(
            rt,
            brush,
            HitRect::new(x1, cy - track_h * 0.5, fill_w, track_h),
            rad,
            colors::ACCENT,
            alpha,
        );
    }

    let kx = x1 + fill_w;
    let kr = metrics::SEEKBAR_KNOB_D * 0.5 * s;
    unsafe {
        brush.SetColor(&hex_color(colors::BLACK, colors::EDGE_ALPHA * alpha));
        rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: kx, y: cy },
                radiusX: kr + edge_w,
                radiusY: kr + edge_w,
            },
            brush,
        );
        brush.SetColor(&hex_color(colors::ACCENT, alpha));
        rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x: kx, y: cy },
                radiusX: kr,
                radiusY: kr,
            },
            brush,
        );
    }

    if focused {
        let hit_h = metrics::SEEKBAR_HIT_H * s;
        draw_focus_ring(
            rt,
            brush,
            HitRect::new(x1, cy - hit_h * 0.5, track_w, hit_h),
            4.0 * s,
            s,
        );
    }
}

/// Minimise, maximise and close, top right (DESIGN.md §6).
fn draw_window_buttons(
    d2d: &D2DContext,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    w: f32,
    st: &RenderState<'_>,
    a: f32,
    hits: &mut Vec<HitZone<ControlId>>,
) {
    let s = st.scale;
    let btn = metrics::BTN_SIZE * s;
    let pad = 6.0 * s;
    let group_w = btn * 3.0 + pad * 2.0;
    let x = w - metrics::CONTROLS_SIDE * s - group_w;
    let y = metrics::WINDOW_BUTTONS_TOP * s;
    let radius = metrics::BTN_RADIUS * s;
    fill_rounded(
        rt,
        brush,
        HitRect::new(x, y, group_w, btn),
        radius,
        colors::BLACK,
        colors::SHAPE_ALPHA * a,
    );
    let max_icon = if st.maximized {
        IconId::Restore
    } else {
        IconId::Maximize
    };
    for (i, (id, icon)) in [
        (ControlId::WinMinimize, IconId::Minimize),
        (ControlId::WinMaximize, max_icon),
        (ControlId::WinClose, IconId::Close),
    ]
    .into_iter()
    .enumerate()
    {
        let r = HitRect::new(x + pad + btn * i as f32, y, btn, btn);
        if st.hover_level(id) > 0.0 {
            fill_rounded(
                rt,
                brush,
                r,
                radius,
                colors::WHITE,
                colors::HOVER_ALPHA * a * st.hover_level(id),
            );
        }
        unsafe {
            brush.SetColor(&hex_color(colors::WHITE, a));
        }
        draw_icon(
            &d2d.factory,
            rt,
            brush,
            &d2d.stroke_style,
            icon,
            r.x + btn * 0.5,
            r.y + btn * 0.5,
            metrics::ICON_PANEL_PX * s,
        );
        if st.focused_control == Some(id) {
            draw_focus_ring(rt, brush, r, radius, s);
        }
        hits.push(HitZone { rect: r, id });
    }
}

/// "Continue from 12:19?  OK  Start again", left, above the timeline (DESIGN.md §11).
fn draw_resume_ask(
    d2d: &D2DContext,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    (w, h): (f32, f32),
    st: &RenderState<'_>,
    hits: &mut Vec<HitZone<ControlId>>,
) {
    // It appears together with the picture, not on the black sheet before it.
    let a = st.resume_ask_alpha * (1.0 - st.cover_alpha);
    let Some(secs) = st.resume_ask.filter(|_| a > 0.01 && st.error.is_none()) else {
        return;
    };
    let s = st.scale;
    let (Some(left), Some(center)) = (
        d2d.text_format(st.lang, 15.0 * s, false, HAlign::Left),
        d2d.text_format(st.lang, 15.0 * s, false, HAlign::Center),
    ) else {
        return;
    };
    let question =
        st.s.continue_from
            .replace("{}", &format_time(secs.max(0.0) as u64));
    let side = if st.popup_mode {
        12.0
    } else {
        metrics::CONTROLS_SIDE
    } * s;
    let l = ResumeAskLayout::compute(
        w,
        h,
        side,
        s,
        d2d.measure_text_width(&question, &left, true),
        d2d.measure_text_width(st.s.ok, &center, false),
        d2d.measure_text_width(st.s.start_again, &center, false),
    );
    let radius = metrics::BTN_RADIUS * s;
    fill_rounded(
        rt,
        brush,
        l.pill,
        radius,
        colors::BLACK,
        colors::SHAPE_ALPHA * a,
    );
    if let Some(r) = l.question {
        d2d.draw_text(
            rt,
            brush,
            &question,
            &left,
            rect_f(r.x, r.y, r.w, r.h),
            hex_color(colors::WHITE, a),
            true,
        );
    }
    for (id, r, label, color) in [
        (ControlId::ResumeOk, l.ok_btn, st.s.ok, colors::ACCENT),
        (
            ControlId::ResumeStartAgain,
            l.again_btn,
            st.s.start_again,
            colors::WHITE,
        ),
    ] {
        let hover = st.hover_level(id);
        if hover > 0.0 {
            fill_rounded(
                rt,
                brush,
                r,
                radius,
                colors::WHITE,
                colors::HOVER_ALPHA * a * hover,
            );
        }
        d2d.draw_text(
            rt,
            brush,
            label,
            &center,
            rect_f(r.x, r.y, r.w, r.h),
            hex_color(color, a),
            false,
        );
        if st.focused_control == Some(id) {
            draw_focus_ring(rt, brush, r, radius, s);
        }
        hits.push(HitZone { rect: r, id });
    }
}

/// Renders the overlay. Returns `(more_max_scroll, more_menu_rect)` for scroll clamping & subtitle overlap check.
#[allow(clippy::too_many_arguments)]
pub fn render_overlay(
    d2d: &D2DContext,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    w: f32,
    h: f32,
    st: &RenderState<'_>,
    hits: &mut Vec<HitZone<ControlId>>,
) -> (f32, Option<HitRect>) {
    hits.clear();
    let s = st.scale;
    let stroke = &d2d.stroke_style;
    let font_15 = d2d.text_format(st.lang, 15.0 * s, false, HAlign::Left);
    let font_15_c = d2d.text_format(st.lang, 15.0 * s, false, HAlign::Center);
    let font_15_r = d2d.text_format(st.lang, 15.0 * s, false, HAlign::Right);
    let font_13_c = d2d.text_format(st.lang, 13.0 * s, false, HAlign::Center);
    let font_18_sb = d2d.text_format(st.lang, 18.0 * s, true, HAlign::Center);

    if st.cover_alpha > 0.0 {
        fill_rect(
            rt,
            brush,
            HitRect::new(0.0, 0.0, w, h),
            colors::BLACK,
            st.cover_alpha,
        );
    }

    if st.is_music && !st.empty_state && st.error.is_none() {
        fill_rect(
            rt,
            brush,
            HitRect::new(0.0, 0.0, w, h),
            colors::MUSIC_BG,
            1.0,
        );
        let (title_size, tx, ty, th) = if st.popup_mode {
            (28.0 * s, 16.0 * s, 12.0 * s, 36.0 * s)
        } else {
            (64.0 * s, 32.0 * s, h - (112.0 + 77.0) * s, 77.0 * s)
        };
        if let Some(tf) = d2d.text_format(st.lang, title_size, true, HAlign::Left) {
            d2d.draw_text(
                rt,
                brush,
                st.song_title,
                &tf,
                rect_f(tx, ty.max(8.0 * s), (w - tx * 2.0).max(1.0), th),
                hex_color(colors::TEXT_1, 1.0),
                false,
            );
        }
    }

    if let Some((kind, fname)) = st.error {
        fill_rect(rt, brush, HitRect::new(0.0, 0.0, w, h), colors::BLACK, 1.0);
        let title = match kind {
            ErrorKind::Missing => st.s.file_missing,
            ErrorKind::CannotPlay => st.s.cannot_play,
        };
        if let Some(ref tf) = font_18_sb {
            d2d.draw_text(
                rt,
                brush,
                title,
                tf,
                rect_f(
                    24.0 * s,
                    h * 0.5 - 32.0 * s,
                    (w - 48.0 * s).max(1.0),
                    28.0 * s,
                ),
                hex_color(colors::TEXT_1, 1.0),
                false,
            );
        }
        if let Some(ref tf) = font_15_c {
            d2d.draw_text(
                rt,
                brush,
                fname,
                tf,
                rect_f(
                    24.0 * s,
                    h * 0.5 + 4.0 * s,
                    (w - 48.0 * s).max(1.0),
                    22.0 * s,
                ),
                hex_color(colors::TEXT_2, 1.0),
                false,
            );
        }
    } else if st.empty_state {
        fill_rect(rt, brush, HitRect::new(0.0, 0.0, w, h), colors::BLACK, 1.0);
        let cy = h * 0.5;
        // In a very low window the title would touch the window buttons.
        if cy >= (86.0 + metrics::TITLE_STRIP_H) * s
            && let Some(ref tf) = font_18_sb
        {
            d2d.draw_text(
                rt,
                brush,
                st.s.nothing_here_yet,
                tf,
                rect_f(24.0 * s, cy - 86.0 * s, (w - 48.0 * s).max(1.0), 28.0 * s),
                hex_color(colors::TEXT_1, 1.0),
                false,
            );
        }
        let bw = 200.0 * s;
        let bh = 44.0 * s;
        let bx = (w - bw) * 0.5;
        let folder_r = HitRect::new(bx, cy - 38.0 * s, bw, bh);
        let files_r = HitRect::new(bx, cy + 16.0 * s, bw, bh);

        let f_hover = st.hover_control == Some(ControlId::EmptyAddFolder);
        fill_rounded(
            rt,
            brush,
            folder_r,
            22.0 * s,
            colors::TEXT_1,
            if f_hover { 0.90 } else { 1.0 },
        );
        if let Some(ref tf) = font_15_c {
            d2d.draw_text(
                rt,
                brush,
                st.s.add_folder,
                tf,
                rect_f(folder_r.x, folder_r.y, folder_r.w, folder_r.h),
                hex_color(colors::SWITCH_KNOB_ON, 1.0),
                false,
            );
        }
        hits.push(HitZone {
            rect: folder_r,
            id: ControlId::EmptyAddFolder,
        });

        let fi_hover = st.hover_control == Some(ControlId::EmptySelectFiles);
        if fi_hover {
            fill_rounded(
                rt,
                brush,
                files_r,
                22.0 * s,
                colors::WHITE,
                colors::HOVER_ALPHA,
            );
        }
        draw_rounded_outline(
            rt,
            brush,
            files_r,
            22.0 * s,
            colors::OUTLINE_BTN,
            1.0,
            (1.0 * s).max(1.0),
        );
        if let Some(ref tf) = font_15_c {
            d2d.draw_text(
                rt,
                brush,
                st.s.select_files,
                tf,
                rect_f(files_r.x, files_r.y, files_r.w, files_r.h),
                hex_color(colors::TEXT_1, 1.0),
                false,
            );
        }
        hits.push(HitZone {
            rect: files_r,
            id: ControlId::EmptySelectFiles,
        });

        if let Some(ref tf) = font_15_c {
            d2d.draw_text(
                rt,
                brush,
                st.s.or_drop_them_here,
                tf,
                rect_f(24.0 * s, cy + 72.0 * s, (w - 48.0 * s).max(1.0), 20.0 * s),
                hex_color(colors::TEXT_2, 1.0),
                false,
            );
        }
    }

    // Toast message pill just above the timeline, centre (DESIGN.md §11)
    if let Some(toast) = st.toast_text
        && st.toast_alpha > 0.01
        && let Some(ref tf) = font_18_sb
    {
        let tw = d2d.measure_text_width(toast, tf, true);
        let ph = 40.0 * s;
        let pw = tw + 36.0 * s;
        let pr = HitRect::new(
            (w - pw) * 0.5,
            h - (metrics::SEEKBAR_CENTRE_FROM_BOTTOM + 16.0) * s - ph,
            pw,
            ph,
        );
        fill_rounded(
            rt,
            brush,
            pr,
            20.0 * s,
            colors::BLACK,
            colors::SHAPE_ALPHA * st.toast_alpha,
        );
        d2d.draw_text(
            rt,
            brush,
            toast,
            tf,
            rect_f(pr.x, pr.y, pr.w, pr.h),
            hex_color(colors::WHITE, st.toast_alpha),
            true,
        );
    }

    draw_resume_ask(d2d, rt, brush, (w, h), st, hits);

    let a = st.controls_alpha.clamp(0.0, 1.0);
    // These screens have no picture to keep clean, so the window can always be closed from them.
    let window_a = if st.empty_state || st.error.is_some() {
        1.0
    } else if st.controls_visible {
        a
    } else {
        0.0
    };
    if window_a > 0.01 && !st.popup_mode && !st.fullscreen {
        draw_window_buttons(d2d, rt, brush, w, st, window_a, hits);
    }
    if !st.controls_visible || a <= 0.01 {
        return (0.0, None);
    }

    let progress = if st.duration_secs > 0.0 {
        st.time_secs / st.duration_secs
    } else {
        0.0
    };

    if st.popup_mode {
        let mode_label = popup_mode_label(st.s, st.popup_on_top);
        let mode_w = font_15
            .as_ref()
            .map(|tf| d2d.measure_text_width(mode_label, tf, false))
            .unwrap_or(100.0 * s);
        let layout = PopupLayout::compute(w, h, s, mode_w);

        draw_seekbar(
            rt,
            brush,
            layout.seek_x1,
            layout.seek_x2,
            layout.seek_y,
            progress,
            s,
            a,
            st.focused_control == Some(ControlId::SeekBar),
        );
        hits.push(HitZone {
            rect: layout.seek_rect,
            id: ControlId::SeekBar,
        });

        fill_rounded(
            rt,
            brush,
            layout.play_btn,
            metrics::BTN_RADIUS * s,
            colors::BLACK,
            colors::SHAPE_ALPHA * a,
        );
        if st.hover_level(ControlId::PlayPause) > 0.0 {
            fill_rounded(
                rt,
                brush,
                layout.play_btn,
                metrics::BTN_RADIUS * s,
                colors::WHITE,
                colors::HOVER_ALPHA * a * st.hover_level(ControlId::PlayPause),
            );
        }
        unsafe {
            brush.SetColor(&hex_color(colors::WHITE, a));
        }
        draw_icon(
            &d2d.factory,
            rt,
            brush,
            stroke,
            if st.paused {
                IconId::Play
            } else {
                IconId::Pause
            },
            layout.play_btn.x + layout.play_btn.w * 0.5,
            layout.play_btn.y + layout.play_btn.h * 0.5,
            metrics::ICON_BTN_PX * s,
        );
        if st.focused_control == Some(ControlId::PlayPause) {
            draw_focus_ring(rt, brush, layout.play_btn, metrics::BTN_RADIUS * s, s);
        }
        hits.push(HitZone {
            rect: layout.play_btn,
            id: ControlId::PlayPause,
        });

        fill_rounded(
            rt,
            brush,
            layout.right_group,
            metrics::BTN_RADIUS * s,
            colors::BLACK,
            colors::SHAPE_ALPHA * a,
        );
        if st.hover_level(ControlId::Popup) > 0.0 {
            fill_rounded(
                rt,
                brush,
                layout.popup_btn,
                metrics::BTN_RADIUS * s,
                colors::WHITE,
                colors::HOVER_ALPHA * a * st.hover_level(ControlId::Popup),
            );
        }
        unsafe {
            brush.SetColor(&hex_color(colors::ACCENT, a));
        }
        draw_icon(
            &d2d.factory,
            rt,
            brush,
            stroke,
            IconId::Popup,
            layout.popup_btn.x + metrics::BTN_RADIUS * s,
            layout.popup_btn.y + metrics::BTN_RADIUS * s,
            metrics::ICON_BTN_PX * s,
        );
        if layout.show_label
            && let Some(ref tf) = font_15
        {
            d2d.draw_text(
                rt,
                brush,
                mode_label,
                tf,
                rect_f(
                    layout.popup_btn.x + 40.0 * s,
                    layout.popup_btn.y,
                    (layout.popup_btn.w - 46.0 * s).max(1.0),
                    layout.popup_btn.h,
                ),
                hex_color(colors::ACCENT, a),
                false,
            );
        }
        if st.focused_control == Some(ControlId::Popup) {
            draw_focus_ring(rt, brush, layout.popup_btn, metrics::BTN_RADIUS * s, s);
        }
        hits.push(HitZone {
            rect: layout.popup_btn,
            id: ControlId::Popup,
        });

        for (r, id, icon) in [
            (layout.playlist_btn, ControlId::Playlist, IconId::Playlist),
            (layout.window_btn, ControlId::PopupWindow, IconId::Window),
            (layout.close_btn, ControlId::PopupClose, IconId::Close),
        ] {
            if st.hover_level(id) > 0.0 {
                fill_rounded(
                    rt,
                    brush,
                    r,
                    metrics::BTN_RADIUS * s,
                    colors::WHITE,
                    colors::HOVER_ALPHA * a * st.hover_level(id),
                );
            }
            unsafe {
                brush.SetColor(&hex_color(colors::WHITE, a));
            }
            draw_icon(
                &d2d.factory,
                rt,
                brush,
                stroke,
                icon,
                r.x + r.w * 0.5,
                r.y + r.h * 0.5,
                metrics::ICON_BTN_PX * s,
            );
            if st.focused_control == Some(id) {
                draw_focus_ring(rt, brush, r, metrics::BTN_RADIUS * s, s);
            }
            hits.push(HitZone { rect: r, id });
        }
        return (0.0, None);
    }

    // Main window controls (DESIGN.md §6)
    let time_str = if st.duration_secs > 0.0 {
        format!(
            "{} / {}",
            format_time(st.time_secs.max(0.0) as u64),
            format_time(st.duration_secs.max(0.0) as u64)
        )
    } else {
        format_time(st.time_secs.max(0.0) as u64)
    };
    let time_w = font_15_c
        .as_ref()
        .map(|tf| d2d.measure_text_width(&time_str, tf, true))
        .unwrap_or(80.0 * s);
    let layout = MainLayout::compute(w, h, s, time_w);

    draw_seekbar(
        rt,
        brush,
        layout.seek_x1,
        layout.seek_x2,
        layout.seek_y,
        progress,
        s,
        a,
        st.focused_control == Some(ControlId::SeekBar),
    );
    hits.push(HitZone {
        rect: layout.seek_rect,
        id: ControlId::SeekBar,
    });

    for (r, id, icon) in [
        (
            layout.play_btn,
            ControlId::PlayPause,
            if st.paused {
                IconId::Play
            } else {
                IconId::Pause
            },
        ),
        (
            layout.vol_btn,
            ControlId::Volume,
            if st.settings.muted || st.settings.volume == 0 {
                IconId::Mute
            } else {
                IconId::Volume
            },
        ),
    ] {
        fill_rounded(
            rt,
            brush,
            r,
            metrics::BTN_RADIUS * s,
            colors::BLACK,
            colors::SHAPE_ALPHA * a,
        );
        if st.hover_level(id) > 0.0 {
            fill_rounded(
                rt,
                brush,
                r,
                metrics::BTN_RADIUS * s,
                colors::WHITE,
                colors::HOVER_ALPHA * a * st.hover_level(id),
            );
        }
        unsafe {
            brush.SetColor(&hex_color(colors::WHITE, a));
        }
        draw_icon(
            &d2d.factory,
            rt,
            brush,
            stroke,
            icon,
            r.x + r.w * 0.5,
            r.y + r.h * 0.5,
            metrics::ICON_BTN_PX * s,
        );
        if st.focused_control == Some(id) {
            draw_focus_ring(rt, brush, r, metrics::BTN_RADIUS * s, s);
        }
        hits.push(HitZone { rect: r, id });
    }
    if let Some(nr) = layout.next_btn {
        fill_rounded(
            rt,
            brush,
            nr,
            metrics::BTN_RADIUS * s,
            colors::BLACK,
            colors::SHAPE_ALPHA * a,
        );
        if st.hover_level(ControlId::Next) > 0.0 {
            fill_rounded(
                rt,
                brush,
                nr,
                metrics::BTN_RADIUS * s,
                colors::WHITE,
                colors::HOVER_ALPHA * a * st.hover_level(ControlId::Next),
            );
        }
        unsafe {
            brush.SetColor(&hex_color(colors::WHITE, a));
        }
        draw_icon(
            &d2d.factory,
            rt,
            brush,
            stroke,
            IconId::Next,
            nr.x + nr.w * 0.5,
            nr.y + nr.h * 0.5,
            metrics::ICON_BTN_PX * s,
        );
        if st.focused_control == Some(ControlId::Next) {
            draw_focus_ring(rt, brush, nr, metrics::BTN_RADIUS * s, s);
        }
        hits.push(HitZone {
            rect: nr,
            id: ControlId::Next,
        });
    }

    if let (Some(pill), Some(tf)) = (layout.time_pill, font_15_c.as_ref()) {
        fill_rounded(
            rt,
            brush,
            pill,
            metrics::BTN_RADIUS * s,
            colors::BLACK,
            colors::SHAPE_ALPHA * a,
        );
        d2d.draw_text(
            rt,
            brush,
            &time_str,
            tf,
            rect_f(pill.x, pill.y, pill.w, pill.h),
            hex_color(colors::WHITE, a),
            true,
        );
    }

    fill_rounded(
        rt,
        brush,
        layout.right_group,
        metrics::BTN_RADIUS * s,
        colors::BLACK,
        colors::SHAPE_ALPHA * a,
    );
    for (r, id, icon, pressed) in [
        (
            layout.playlist_btn,
            ControlId::Playlist,
            IconId::Playlist,
            st.panel_open,
        ),
        (layout.popup_btn, ControlId::Popup, IconId::Popup, false),
        (layout.more_btn, ControlId::More, IconId::More, st.more_open),
        (
            layout.fullscreen_btn,
            ControlId::Fullscreen,
            IconId::Fullscreen,
            st.fullscreen,
        ),
    ] {
        if pressed {
            fill_rounded(
                rt,
                brush,
                r,
                metrics::BTN_RADIUS * s,
                colors::WHITE,
                colors::PRESS_ALPHA * a,
            );
        } else if st.hover_level(id) > 0.0 {
            fill_rounded(
                rt,
                brush,
                r,
                metrics::BTN_RADIUS * s,
                colors::WHITE,
                colors::HOVER_ALPHA * a * st.hover_level(id),
            );
        }
        unsafe {
            brush.SetColor(&hex_color(colors::WHITE, a));
        }
        draw_icon(
            &d2d.factory,
            rt,
            brush,
            stroke,
            icon,
            r.x + r.w * 0.5,
            r.y + r.h * 0.5,
            metrics::ICON_BTN_PX * s,
        );
        if st.focused_control == Some(id) {
            draw_focus_ring(rt, brush, r, metrics::BTN_RADIUS * s, s);
        }
        hits.push(HitZone { rect: r, id });
    }

    if st.volume_open && !st.more_open {
        let (panel, track) = volume_bar(layout.vol_btn, s);
        fill_rounded(rt, brush, panel, metrics::BTN_RADIUS * s, colors::PANEL, a);
        if let Some(ref tf) = font_13_c {
            let text = st.settings.volume.to_string();
            let r = rect_f(panel.x, panel.y + 8.0 * s, panel.w, 24.0 * s);
            d2d.draw_text(rt, brush, &text, tf, r, hex_color(colors::TEXT_1, a), true);
        }
        let level = if st.settings.muted {
            0
        } else {
            st.settings.volume
        };
        let fill = track.h * level as f32 / metrics::VOLUME_MAX as f32;
        let knob_y = track.y + track.h - fill;
        fill_rounded(rt, brush, track, 2.0 * s, colors::TRACK, a);
        let filled = HitRect::new(track.x, knob_y, track.w, fill.max(0.1));
        fill_rounded(rt, brush, filled, 2.0 * s, colors::ACCENT, a);
        // Mark at 100%, the normal volume.
        let mark = HitRect::new(track.x - 4.0 * s, track.y + track.h * 0.5, 12.0 * s, s);
        fill_rect(rt, brush, mark, colors::TRACK, a);
        fill_knob(
            rt,
            brush,
            track.x + track.w * 0.5,
            knob_y,
            6.0 * s,
            colors::ACCENT,
            a,
        );
        hits.push(HitZone {
            rect: panel,
            id: ControlId::VolumeBar,
        });
    }

    // Hover playlist small view (DESIGN.md §9, picture 06)
    if st.hover_view_open
        && !st.more_open
        && !st.panel_open
        && let Some(pl) = st.hover_playlist
    {
        let items = &pl.items;
        let show_count = items.len().min(5);
        if show_count > 0 {
            let cur = st.current_index.unwrap_or(0);
            let start = if items.len() <= 5 || cur < 2 {
                0
            } else if cur + 3 > items.len() {
                items.len() - 5
            } else {
                cur - 2
            };
            let mw = metrics::HOVER_VIEW_W * s;
            let pad = metrics::MENU_PAD * s;
            let row_h = metrics::MENU_ROW_H * s;
            let mh = pad * 2.0 + show_count as f32 * row_h;
            let mx = w - metrics::CONTROLS_SIDE * s - mw;
            let my = h - metrics::MORE_MENU_BOTTOM * s - mh;
            fill_rounded(
                rt,
                brush,
                HitRect::new(mx, my, mw, mh),
                metrics::MENU_RADIUS * s,
                colors::PANEL,
                1.0,
            );
            for offset in 0..show_count {
                let idx = start + offset;
                let item = &items[idx];
                let rr = HitRect::new(
                    mx + pad,
                    my + pad + offset as f32 * row_h,
                    mw - pad * 2.0,
                    row_h,
                );
                let is_cur = st.current_index == Some(idx);
                if is_cur || st.hover_control == Some(ControlId::HoverItem(idx)) {
                    fill_rounded(
                        rt,
                        brush,
                        rr,
                        metrics::MENU_ROW_RADIUS * s,
                        colors::ROW_ACTIVE,
                        1.0,
                    );
                }
                if let Some(ref tf) = font_15 {
                    d2d.draw_text(
                        rt,
                        brush,
                        &format!("{}", idx + 1),
                        tf,
                        rect_f(rr.x + 12.0 * s, rr.y, 26.0 * s, rr.h),
                        hex_color(colors::TEXT_2, 1.0),
                        true,
                    );
                    d2d.draw_text(
                        rt,
                        brush,
                        &item.name,
                        tf,
                        rect_f(rr.x + 38.0 * s, rr.y, (rr.w - 50.0 * s).max(1.0), rr.h),
                        hex_color(
                            if is_cur {
                                colors::ACCENT
                            } else {
                                colors::TEXT_1
                            },
                            1.0,
                        ),
                        false,
                    );
                }
                hits.push(HitZone {
                    rect: rr,
                    id: ControlId::HoverItem(idx),
                });
            }
        }
    }

    if st.more_open {
        return render_more_menu(
            d2d,
            rt,
            brush,
            w,
            h,
            st,
            font_15.as_ref(),
            font_15_r.as_ref(),
            hits,
        );
    }

    (0.0, None)
}

impl RenderState<'_> {
    /// How strongly a control is lit by the pointer, 0..=1.
    fn hover_level(&self, id: ControlId) -> f32 {
        if self.hover_control == Some(id) {
            self.hover_t
        } else if self.hover_from == Some(id) {
            1.0 - self.hover_t
        } else {
            0.0
        }
    }
}

/// Rows of the subtitle style page: size, height, text color and opacity, background color and opacity.
const STYLE_ROWS: usize = 6;

/// (value, lowest, highest) of a slider row, or None for a color row.
pub fn style_value(st: &Settings, row: usize) -> Option<(i32, i32, i32)> {
    match row {
        0 => Some((st.sub_size, metrics::SUB_SIZE_MIN, metrics::SUB_SIZE_MAX)),
        1 => Some((st.sub_position, 0, 100)),
        3 => Some((st.sub_opacity, metrics::SUB_OPACITY_MIN, 100)),
        5 => Some((st.sub_back_opacity, 0, 100)),
        _ => None,
    }
}

fn fill_knob(
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    x: f32,
    y: f32,
    r: f32,
    color: u32,
    alpha: f32,
) {
    unsafe {
        brush.SetColor(&hex_color(color, alpha));
        rt.FillEllipse(
            &D2D1_ELLIPSE {
                point: D2D_POINT_2F { x, y },
                radiusX: r,
                radiusY: r,
            },
            brush,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_style_row(
    d2d: &D2DContext,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    st: &RenderState<'_>,
    row: usize,
    r: HitRect,
    hit: HitRect,
    font: Option<&IDWriteTextFormat>,
    font_right: Option<&IDWriteTextFormat>,
    hits: &mut Vec<HitZone<ControlId>>,
) {
    let s = st.scale;
    let label = [
        st.s.sub_size,
        st.s.sub_height,
        st.s.sub_text,
        st.s.sub_text_opacity,
        st.s.sub_back,
        st.s.sub_back_opacity,
    ][row];
    let slider = style_value(st.settings, row);
    let (label_w, label_h) = if slider.is_some() {
        (r.w - 76.0 * s, 24.0 * s)
    } else {
        (108.0 * s, r.h)
    };
    if let Some(tf) = font {
        let text_r = rect_f(r.x + 12.0 * s, r.y, label_w, label_h);
        d2d.draw_text(
            rt,
            brush,
            label,
            tf,
            text_r,
            hex_color(colors::TEXT_1, 1.0),
            false,
        );
    }
    if let Some((value, min, max)) = slider {
        let track = style_track(r, s);
        let mid = track.y + track.h * 0.5;
        let fill = track.w * (value - min) as f32 / (max - min) as f32;
        fill_rounded(rt, brush, track, 2.0 * s, colors::TRACK, 1.0);
        if fill > 0.0 {
            let filled = HitRect::new(track.x, track.y, fill, track.h);
            fill_rounded(rt, brush, filled, 2.0 * s, colors::ACCENT, 1.0);
        }
        fill_knob(rt, brush, track.x + fill, mid, 6.0 * s, colors::ACCENT, 1.0);
        if let Some(tf) = font_right {
            let text_r = rect_f(r.x + r.w - 64.0 * s, r.y, 52.0 * s, label_h);
            let text = format!("{value}%");
            d2d.draw_text(
                rt,
                brush,
                &text,
                tf,
                text_r,
                hex_color(colors::TEXT_2, 1.0),
                true,
            );
        }
        hits.push(HitZone {
            rect: hit,
            id: ControlId::StyleSlider(row),
        });
        return;
    }
    let chosen = if row == 2 {
        st.settings.sub_color
    } else {
        st.settings.sub_back_color
    };
    let mid = r.y + r.h * 0.5;
    let palette_x = r.x + 116.0 * s;
    let step = (r.x + r.w - 6.0 * s - palette_x) / contracts::SUB_COLORS.len() as f32;
    for (i, color) in contracts::SUB_COLORS.into_iter().enumerate() {
        let x = palette_x + step * (i as f32 + 0.5);
        let ring = if chosen == i as i32 {
            colors::ACCENT
        } else {
            colors::DIVIDER
        };
        fill_knob(
            rt,
            brush,
            x,
            mid,
            if chosen == i as i32 { 11.0 } else { 9.0 } * s,
            ring,
            1.0,
        );
        fill_knob(rt, brush, x, mid, 8.0 * s, color, 1.0);
        let cell = HitRect::new(palette_x + step * i as f32, r.y, step, r.h);
        if let Some(rect) = intersect_rect(cell, hit) {
            hits.push(HitZone {
                rect,
                id: ControlId::StyleColor(row, i),
            });
        }
    }
}

fn more_root_rows(st: &RenderState<'_>) -> Vec<(&'static str, String)> {
    let audio_val = st
        .audio_tracks
        .iter()
        .find(|t| t.selected)
        .map(|t| format_lang_label(t.lang.as_deref(), t.title.as_deref()))
        .unwrap_or_else(|| st.s.off.to_string());
    let sub_val = st
        .sub_tracks
        .iter()
        .find(|t| t.selected)
        .map(|t| format_lang_label(t.lang.as_deref(), t.title.as_deref()))
        .unwrap_or_else(|| st.s.off.to_string());
    vec![
        (st.s.speed, format_speed(st.settings.speed)),
        (st.s.audio_language, audio_val),
        (st.s.video_light, format_light(st.settings.video_light)),
        (
            st.s.picture,
            picture_label(st.s, st.picture_mode).to_string(),
        ),
        (st.s.subtitles, sub_val),
        (
            st.s.shuffle,
            on_off_label(st.s, st.settings.shuffle).to_string(),
        ),
        (
            st.s.repeat,
            repeat_label(st.s, st.settings.repeat).to_string(),
        ),
        (
            st.s.play_next,
            on_off_label(st.s, st.settings.play_next).to_string(),
        ),
    ]
}

fn more_page_choices(st: &RenderState<'_>) -> (&'static str, Vec<(String, bool)>) {
    match st.more_page {
        MorePage::Root => ("", vec![]),
        MorePage::SubStyle => (st.s.sub_style, vec![]),
        MorePage::Speed => {
            let mut v = Vec::new();
            let mut sp = metrics::SPEED_MIN;
            while sp <= metrics::SPEED_MAX {
                v.push((format_speed(sp), (st.settings.speed - sp).abs() < 0.01));
                sp += metrics::SPEED_STEP;
            }
            (st.s.speed, v)
        }
        MorePage::Audio => {
            let v = st
                .audio_tracks
                .iter()
                .map(|t| {
                    (
                        format_lang_label(t.lang.as_deref(), t.title.as_deref()),
                        t.selected,
                    )
                })
                .collect();
            (st.s.audio_language, v)
        }
        MorePage::VideoLight => {
            let v = (metrics::LIGHT_MIN..=metrics::LIGHT_MAX)
                .step_by(metrics::LIGHT_MENU_STEP as usize)
                .map(|l| (format_light(l), st.settings.video_light == l))
                .collect();
            (st.s.video_light, v)
        }
        MorePage::Picture => {
            let v = (0..contracts::PICTURE_MODES.len())
                .map(|i| (picture_label(st.s, i).to_string(), st.picture_mode == i))
                .collect();
            (st.s.picture, v)
        }
        MorePage::Subtitles => {
            let any_sel = st.sub_tracks.iter().any(|t| t.selected);
            let mut v = vec![(st.s.off.to_string(), !any_sel)];
            for t in st.sub_tracks {
                v.push((
                    format_lang_label(t.lang.as_deref(), t.title.as_deref()),
                    t.selected,
                ));
            }
            v.push((st.s.add_file.to_string(), false));
            v.push((st.s.sub_style.to_string(), false));
            (st.s.subtitles, v)
        }
        MorePage::Shuffle => (
            st.s.shuffle,
            vec![
                (st.s.off.to_string(), !st.settings.shuffle),
                (st.s.on.to_string(), st.settings.shuffle),
            ],
        ),
        MorePage::Repeat => (
            st.s.repeat,
            vec![
                (
                    st.s.off.to_string(),
                    st.settings.repeat == contracts::RepeatMode::Off,
                ),
                (
                    st.s.one.to_string(),
                    st.settings.repeat == contracts::RepeatMode::One,
                ),
                (
                    st.s.all.to_string(),
                    st.settings.repeat == contracts::RepeatMode::All,
                ),
            ],
        ),
        MorePage::PlayNext => (
            st.s.play_next,
            vec![
                (st.s.on.to_string(), st.settings.play_next),
                (st.s.off.to_string(), !st.settings.play_next),
            ],
        ),
    }
}

#[allow(clippy::too_many_arguments)]
fn render_more_menu(
    d2d: &D2DContext,
    rt: &ID2D1RenderTarget,
    brush: &ID2D1SolidColorBrush,
    w: f32,
    h: f32,
    st: &RenderState<'_>,
    font_15: Option<&IDWriteTextFormat>,
    font_15_r: Option<&IDWriteTextFormat>,
    hits: &mut Vec<HitZone<ControlId>>,
) -> (f32, Option<HitRect>) {
    let s = st.scale;
    let stroke = &d2d.stroke_style;
    let mw = metrics::MORE_MENU_W * s;
    let pad = metrics::MENU_PAD * s;
    let row_h = metrics::MENU_ROW_H * s;
    let mx = (w - metrics::CONTROLS_SIDE * s - mw).max(8.0 * s);
    let max_h = (h - metrics::MORE_MENU_BOTTOM * s - 16.0 * s).max(row_h + pad * 2.0);

    let (row_count, header_title, choices) = if st.more_page == MorePage::Root {
        (more_root_rows(st).len(), "", vec![])
    } else {
        let (title, ch) = more_page_choices(st);
        let rows = if st.more_page == MorePage::SubStyle {
            STYLE_ROWS
        } else {
            ch.len()
        };
        (rows + 1, title, ch)
    };

    let content_h = pad * 2.0 + row_count as f32 * row_h;
    let mh = content_h.min(max_h);
    let my = h - metrics::MORE_MENU_BOTTOM * s - mh;
    let menu_r = HitRect::new(mx, my, mw, mh);
    let clip_r = HitRect::new(
        menu_r.x,
        menu_r.y + pad,
        menu_r.w,
        (menu_r.h - pad * 2.0).max(1.0),
    );
    let max_scroll = (content_h - mh).max(0.0);

    fill_rounded(
        rt,
        brush,
        menu_r,
        metrics::MENU_RADIUS * s,
        colors::PANEL,
        1.0,
    );

    let scroll = st.more_scroll.clamp(0.0, max_scroll);
    unsafe {
        rt.PushAxisAlignedClip(
            &rect_f(clip_r.x, clip_r.y, clip_r.w, clip_r.h),
            D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
        );
    }

    if st.more_page == MorePage::Root {
        let rows = more_root_rows(st);
        for (idx, (label, val)) in rows.iter().enumerate() {
            let rr = HitRect::new(
                mx + pad,
                my + pad + idx as f32 * row_h - scroll,
                mw - pad * 2.0,
                row_h,
            );
            let Some(hit_r) = intersect_rect(rr, clip_r) else {
                continue;
            };
            if st.hover_control == Some(ControlId::MoreRow(idx)) {
                fill_rounded(
                    rt,
                    brush,
                    rr,
                    metrics::MENU_ROW_RADIUS * s,
                    colors::ROW_ACTIVE,
                    1.0,
                );
            }
            // Measure value first so label and value never overlap.
            let right_edge = rr.x + rr.w - 30.0 * s;
            let val_w = font_15_r
                .map(|tf| d2d.measure_text_width(val, tf, true).min(rr.w * 0.45))
                .unwrap_or(rr.w * 0.3);
            let val_x = (right_edge - val_w).max(rr.x + rr.w * 0.45);
            if let Some(tf) = font_15 {
                let lbl_w = (val_x - 8.0 * s - (rr.x + 12.0 * s)).max(1.0);
                d2d.draw_text(
                    rt,
                    brush,
                    label,
                    tf,
                    rect_f(rr.x + 12.0 * s, rr.y, lbl_w, rr.h),
                    hex_color(colors::TEXT_1, 1.0),
                    false,
                );
            }
            if let Some(tf_r) = font_15_r {
                d2d.draw_text(
                    rt,
                    brush,
                    val,
                    tf_r,
                    rect_f(val_x, rr.y, (right_edge - val_x).max(1.0), rr.h),
                    hex_color(colors::TEXT_2, 1.0),
                    true,
                );
            }
            unsafe {
                brush.SetColor(&hex_color(colors::TEXT_2, 1.0));
            }
            draw_icon(
                &d2d.factory,
                rt,
                brush,
                stroke,
                IconId::ChevronRight,
                rr.x + rr.w - 16.0 * s,
                rr.y + rr.h * 0.5,
                metrics::ICON_CHEVRON_PX * s,
            );
            hits.push(HitZone {
                rect: hit_r,
                id: ControlId::MoreRow(idx),
            });
        }
    } else {
        let back_r = HitRect::new(mx + pad, my + pad - scroll, mw - pad * 2.0, row_h);
        if let Some(hit_r) = intersect_rect(back_r, clip_r) {
            if st.hover_control == Some(ControlId::MoreBack) {
                fill_rounded(
                    rt,
                    brush,
                    back_r,
                    metrics::MENU_ROW_RADIUS * s,
                    colors::ROW_ACTIVE,
                    1.0,
                );
            }
            unsafe {
                brush.SetColor(&hex_color(colors::TEXT_1, 1.0));
            }
            draw_icon(
                &d2d.factory,
                rt,
                brush,
                stroke,
                IconId::Back,
                back_r.x + 20.0 * s,
                back_r.y + back_r.h * 0.5,
                metrics::ICON_PANEL_PX * s,
            );
            if let Some(tf) = font_15 {
                d2d.draw_text(
                    rt,
                    brush,
                    header_title,
                    tf,
                    rect_f(
                        back_r.x + 42.0 * s,
                        back_r.y,
                        (back_r.w - 54.0 * s).max(1.0),
                        back_r.h,
                    ),
                    hex_color(colors::TEXT_1, 1.0),
                    false,
                );
            }
            if st.more_page == MorePage::SubStyle
                && let Some(tf) = d2d.text_format(st.lang, 18.0 * s, true, HAlign::Center)
            {
                let sample = HitRect::new(
                    back_r.x + back_r.w - 70.0 * s,
                    back_r.y + 6.0 * s,
                    60.0 * s,
                    32.0 * s,
                );
                let style = st.settings;
                fill_rounded(rt, brush, sample, 6.0 * s, 0x888888, 1.0);
                fill_rounded(
                    rt,
                    brush,
                    sample,
                    6.0 * s,
                    contracts::SUB_COLORS[style.sub_back_color as usize],
                    style.sub_back_opacity as f32 / 100.0,
                );
                d2d.draw_text(
                    rt,
                    brush,
                    "Aa",
                    &tf,
                    rect_f(sample.x, sample.y, sample.w, sample.h),
                    hex_color(
                        contracts::SUB_COLORS[style.sub_color as usize],
                        style.sub_opacity as f32 / 100.0,
                    ),
                    false,
                );
            }
            hits.push(HitZone {
                rect: hit_r,
                id: ControlId::MoreBack,
            });
        }

        for idx in 0..if st.more_page == MorePage::SubStyle {
            STYLE_ROWS
        } else {
            0
        } {
            let y = my + pad + (idx + 1) as f32 * row_h - scroll;
            let rr = HitRect::new(mx + pad, y, mw - pad * 2.0, row_h);
            if let Some(hit_r) = intersect_rect(rr, clip_r) {
                draw_style_row(d2d, rt, brush, st, idx, rr, hit_r, font_15, font_15_r, hits);
            }
        }

        for (idx, (label, selected)) in choices.iter().enumerate() {
            let rr = HitRect::new(
                mx + pad,
                my + pad + (idx + 1) as f32 * row_h - scroll,
                mw - pad * 2.0,
                row_h,
            );
            let Some(hit_r) = intersect_rect(rr, clip_r) else {
                continue;
            };
            if st.hover_control == Some(ControlId::MoreChoice(idx)) {
                fill_rounded(
                    rt,
                    brush,
                    rr,
                    metrics::MENU_ROW_RADIUS * s,
                    colors::ROW_ACTIVE,
                    1.0,
                );
            }
            if let Some(tf) = font_15 {
                d2d.draw_text(
                    rt,
                    brush,
                    label,
                    tf,
                    rect_f(rr.x + 42.0 * s, rr.y, (rr.w - 54.0 * s).max(1.0), rr.h),
                    hex_color(
                        if *selected {
                            colors::ACCENT
                        } else {
                            colors::TEXT_1
                        },
                        1.0,
                    ),
                    true,
                );
            }
            hits.push(HitZone {
                rect: hit_r,
                id: ControlId::MoreChoice(idx),
            });
        }
    }

    unsafe { rt.PopAxisAlignedClip() };
    (max_scroll, Some(menu_r))
}

/// Renders the playlist side panel. Returns `panel_max_scroll` for wheel clamping.
pub fn render_side_panel(
    d2d: &D2DContext,
    surface: &mut PanelSurface,
    w: f32,
    h: f32,
    st: &PanelRenderState<'_>,
    hits: &mut Vec<HitZone<PanelHit>>,
) -> f32 {
    hits.clear();
    let s = st.scale;
    let stroke = &d2d.stroke_style;
    let line_h = (1.0 * s).max(1.0);
    let header_h = metrics::PANEL_HEADER_H * s;
    let footer_h = if st.compact {
        0.0
    } else {
        metrics::PANEL_FOOTER_H * s
    };
    let list_y = header_h;
    let list_h = (h - header_h - footer_h).max(1.0);
    let list_clip = HitRect::new(0.0, list_y, w, list_h);
    let active = st.playlists.get(st.active_idx).copied();

    let font_15 = d2d.text_format(st.lang, 15.0 * s, false, HAlign::Left);
    let font_15_sb = d2d.text_format(st.lang, 15.0 * s, true, HAlign::Left);
    let font_15_r = d2d.text_format(st.lang, 15.0 * s, false, HAlign::Right);
    let font_14 = d2d.text_format(st.lang, 14.0 * s, false, HAlign::Left);
    let font_11 = d2d.text_format(st.lang, 11.0 * s, false, HAlign::Center);

    // Preload visible thumbnails using exact per-item row height.
    let mut loaded_thumbs = Vec::new();
    let mut total_content_h = 0.0_f32;
    if let Some(pl) = active {
        let mut y_acc = 0.0_f32;
        for item in &pl.items {
            let row_h = panel_row_h(item.kind, st.compact) * s;
            let ry = list_y + y_acc - st.scroll_y;
            if item.kind == MediaKind::Video
                && !st.compact
                && ry + row_h >= list_y
                && ry <= list_y + list_h
            {
                let hash = util::path_hash_hex(&item.path);
                let png = st.thumb_dir.join(format!("{hash}.png"));
                loaded_thumbs.push(surface.get_or_load_thumb(d2d, &hash, &png));
            } else {
                loaded_thumbs.push(None);
            }
            y_acc += row_h;
        }
        total_content_h = y_acc;
    }
    let max_scroll = (total_content_h - list_h).max(0.0);
    let scroll = st.scroll_y.clamp(0.0, max_scroll);

    surface.begin_draw(colors::PANEL);
    let rt = surface.render_target();
    let brush = &surface.brush;

    // Left border divider when floating over video
    fill_rect(
        &rt,
        brush,
        HitRect::new(0.0, 0.0, line_h, h),
        colors::DIVIDER,
        1.0,
    );

    // Header (52 high)
    if st.edit_mode {
        let field_r = HitRect::new(12.0 * s, 8.0 * s, (w - 60.0 * s).max(40.0 * s), 36.0 * s);
        fill_rounded(&rt, brush, field_r, 8.0 * s, colors::FIELD_BG, 1.0);
        draw_rounded_outline(&rt, brush, field_r, 8.0 * s, colors::TRACK, 1.0, line_h);
        if let Some(ref tf) = font_15 {
            d2d.draw_text(
                &rt,
                brush,
                st.edit_name,
                tf,
                rect_f(
                    field_r.x + 10.0 * s,
                    field_r.y,
                    (field_r.w - 20.0 * s).max(1.0),
                    field_r.h,
                ),
                hex_color(colors::TEXT_1, 1.0),
                false,
            );
        }
        hits.push(HitZone {
            rect: field_r,
            id: PanelHit::NameField,
        });
    } else if let Some(pl) = active {
        let title_r = HitRect::new(4.0 * s, 4.0 * s, (w - 56.0 * s).max(40.0 * s), 44.0 * s);
        if st.hover_hit == Some(PanelHit::TitleDropdown) {
            fill_rounded(&rt, brush, title_r, 8.0 * s, colors::ROW_ACTIVE, 1.0);
        }
        if let Some(ref tf) = font_15_sb {
            let max_tw = (title_r.w - 36.0 * s).max(1.0);
            let tw = d2d.measure_text_width(&pl.name, tf, false).min(max_tw);
            d2d.draw_text(
                &rt,
                brush,
                &pl.name,
                tf,
                rect_f(12.0 * s, 0.0, tw + 4.0 * s, header_h),
                hex_color(colors::TEXT_1, 1.0),
                false,
            );
            unsafe {
                brush.SetColor(&hex_color(colors::TEXT_2, 1.0));
            }
            draw_icon(
                &d2d.factory,
                &rt,
                brush,
                stroke,
                IconId::Down,
                12.0 * s + tw + 16.0 * s,
                header_h * 0.5,
                metrics::ICON_PANEL_PX * s,
            );
        }
        hits.push(HitZone {
            rect: title_r,
            id: PanelHit::TitleDropdown,
        });
    }

    let close_r = HitRect::new(w - 48.0 * s, 4.0 * s, 44.0 * s, 44.0 * s);
    if st.hover_hit == Some(PanelHit::ClosePanel) {
        fill_rounded(&rt, brush, close_r, 22.0 * s, colors::ROW_ACTIVE, 1.0);
    }
    unsafe {
        brush.SetColor(&hex_color(colors::TEXT_1, 1.0));
    }
    draw_icon(
        &d2d.factory,
        &rt,
        brush,
        stroke,
        IconId::Close,
        close_r.x + close_r.w * 0.5,
        close_r.y + close_r.h * 0.5,
        metrics::ICON_PANEL_PX * s,
    );
    hits.push(HitZone {
        rect: close_r,
        id: PanelHit::ClosePanel,
    });

    fill_rect(
        &rt,
        brush,
        HitRect::new(0.0, snap_px(header_h - line_h), w, line_h),
        colors::DIVIDER,
        1.0,
    );

    // Items list
    unsafe {
        rt.PushAxisAlignedClip(
            &rect_f(list_clip.x, list_clip.y, list_clip.w, list_clip.h),
            D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
        );
    }

    if let Some(pl) = active {
        let dc_opt = rt.cast::<ID2D1DeviceContext>().ok();
        let mut y = list_y - scroll;
        for (idx, item) in pl.items.iter().enumerate() {
            let is_video = item.kind == MediaKind::Video && !st.compact;
            let row_h = panel_row_h(item.kind, st.compact) * s;
            let rr = HitRect::new(0.0, y, w, row_h);
            if let Some(clipped_rr) = intersect_rect(rr, list_clip) {
                let is_cur = st.current_index == Some(idx)
                    || st.playing_path.is_some_and(|p| p == item.path.as_path());
                if is_cur || st.hover_hit == Some(PanelHit::ItemPlay(idx)) {
                    fill_rect(&rt, brush, rr, colors::ROW_ACTIVE, 1.0);
                }
                let right_reserve = if st.edit_mode { 84.0 * s } else { 12.0 * s };

                if is_video {
                    let tx = 12.0 * s;
                    let ty = y + (row_h - metrics::THUMB_H * s) * 0.5;
                    let tw = metrics::THUMB_W * s;
                    let th = metrics::THUMB_H * s;
                    let tr = HitRect::new(tx, ty, tw, th);
                    fill_rounded(&rt, brush, tr, 6.0 * s, colors::ROW_ACTIVE, 1.0);

                    let prog_opt = (st.progress_fn)(&item.path).filter(|p| *p > 0.01);
                    let bmp_opt = loaded_thumbs.get(idx).and_then(|o| o.as_ref());
                    if bmp_opt.is_some() || prog_opt.is_some() {
                        // Clip bitmap & progress bar strictly to radius-6 rounded rect (DESIGN.md §9).
                        let mask = unsafe {
                            d2d.factory
                                .CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT {
                                    rect: rect_f(tr.x, tr.y, tr.w, tr.h),
                                    radiusX: 6.0 * s,
                                    radiusY: 6.0 * s,
                                })
                        }
                        .ok();
                        let pushed = if let (Some(dc), Some(geo)) = (dc_opt.as_ref(), mask.as_ref())
                        {
                            let params = D2D1_LAYER_PARAMETERS1 {
                                contentBounds: rect_f(tr.x, tr.y, tr.w, tr.h),
                                geometricMask: unsafe { std::mem::transmute_copy(geo) },
                                // The default is all zeros, which hides everything in the layer.
                                maskTransform: Matrix3x2::identity(),
                                opacity: 1.0,
                                ..Default::default()
                            };
                            unsafe {
                                dc.PushLayer(&params, None);
                            }
                            true
                        } else {
                            false
                        };
                        if let Some(bmp) = bmp_opt {
                            unsafe {
                                rt.DrawBitmap(
                                    bmp,
                                    Some(&rect_f(tr.x, tr.y, tr.w, tr.h)),
                                    1.0,
                                    D2D1_BITMAP_INTERPOLATION_MODE_LINEAR,
                                    None,
                                );
                            }
                        }
                        if let Some(prog) = prog_opt {
                            let bar_h = 3.0 * s;
                            fill_rect(
                                &rt,
                                brush,
                                HitRect::new(
                                    tr.x,
                                    tr.y + tr.h - bar_h,
                                    tr.w * prog.clamp(0.0, 1.0),
                                    bar_h,
                                ),
                                colors::ACCENT,
                                1.0,
                            );
                        }
                        if pushed && let Some(dc) = dc_opt.as_ref() {
                            unsafe {
                                dc.PopLayer();
                            }
                        }
                    }

                    if let (Some(dur), Some(tf)) = (item.duration_secs, font_11.as_ref()) {
                        let label = format_time(dur);
                        let bw = d2d.measure_text_width(&label, tf, true).ceil() + 8.0 * s;
                        let bh = 16.0 * s;
                        let badge = HitRect::new(
                            tr.x + tw - bw - 4.0 * s,
                            tr.y + th - bh - 5.0 * s,
                            bw,
                            bh,
                        );
                        fill_rounded(&rt, brush, badge, 4.0 * s, colors::BLACK, 0.75);
                        d2d.draw_text(
                            &rt,
                            brush,
                            &label,
                            tf,
                            rect_f(badge.x, badge.y, badge.w, badge.h),
                            hex_color(colors::TEXT_1, 1.0),
                            true,
                        );
                    }

                    let text_x = tx + tw + 12.0 * s;
                    let text_w = (w - text_x - right_reserve).max(1.0);
                    if let Some(ref tf) = font_14 {
                        d2d.draw_text_wrapped(
                            &rt,
                            brush,
                            &item.name,
                            tf,
                            rect_f(text_x, y + 6.0 * s, text_w, row_h - 12.0 * s),
                            hex_color(
                                if is_cur {
                                    colors::ACCENT
                                } else {
                                    colors::TEXT_1
                                },
                                1.0,
                            ),
                        );
                    }
                } else if let Some(ref tf) = font_14 {
                    d2d.draw_text(
                        &rt,
                        brush,
                        &format!("{}", idx + 1),
                        tf,
                        rect_f(12.0 * s, y, 26.0 * s, row_h),
                        hex_color(colors::TEXT_2, 1.0),
                        true,
                    );
                    d2d.draw_text_wrapped(
                        &rt,
                        brush,
                        &item.name,
                        tf,
                        rect_f(38.0 * s, y, (w - 38.0 * s - right_reserve).max(1.0), row_h),
                        hex_color(
                            if is_cur {
                                colors::ACCENT
                            } else {
                                colors::TEXT_1
                            },
                            1.0,
                        ),
                    );
                }

                if st.edit_mode {
                    let btn = 36.0 * s;
                    let by = y + (row_h - btn) * 0.5;
                    let up_r = HitRect::new(w - btn * 2.0 - 8.0 * s, by, btn, btn);
                    let rm_r = HitRect::new(w - btn - 4.0 * s, by, btn, btn);
                    if st.hover_hit == Some(PanelHit::ItemMoveUp(idx)) {
                        fill_rounded(
                            &rt,
                            brush,
                            up_r,
                            8.0 * s,
                            colors::WHITE,
                            colors::HOVER_ALPHA,
                        );
                    }
                    if st.hover_hit == Some(PanelHit::ItemRemove(idx)) {
                        fill_rounded(
                            &rt,
                            brush,
                            rm_r,
                            8.0 * s,
                            colors::WHITE,
                            colors::HOVER_ALPHA,
                        );
                    }
                    unsafe {
                        brush.SetColor(&hex_color(
                            if idx > 0 {
                                colors::TEXT_1
                            } else {
                                colors::SWITCH_OFF
                            },
                            1.0,
                        ));
                    }
                    draw_icon(
                        &d2d.factory,
                        &rt,
                        brush,
                        stroke,
                        IconId::Up,
                        up_r.x + up_r.w * 0.5,
                        up_r.y + up_r.h * 0.5,
                        metrics::ICON_PANEL_PX * s,
                    );
                    unsafe {
                        brush.SetColor(&hex_color(colors::TEXT_1, 1.0));
                    }
                    draw_icon(
                        &d2d.factory,
                        &rt,
                        brush,
                        stroke,
                        IconId::Close,
                        rm_r.x + rm_r.w * 0.5,
                        rm_r.y + rm_r.h * 0.5,
                        metrics::ICON_PANEL_PX * s,
                    );
                    if let Some(p_r) = intersect_rect(
                        HitRect::new(0.0, y, (up_r.x - 2.0).max(1.0), row_h),
                        list_clip,
                    ) {
                        hits.push(HitZone {
                            rect: p_r,
                            id: PanelHit::ItemPlay(idx),
                        });
                    }
                    if let Some(u_r) = intersect_rect(up_r, list_clip) {
                        hits.push(HitZone {
                            rect: u_r,
                            id: PanelHit::ItemMoveUp(idx),
                        });
                    }
                    if let Some(r_r) = intersect_rect(rm_r, list_clip) {
                        hits.push(HitZone {
                            rect: r_r,
                            id: PanelHit::ItemRemove(idx),
                        });
                    }
                } else {
                    hits.push(HitZone {
                        rect: clipped_rr,
                        id: PanelHit::ItemPlay(idx),
                    });
                }
            }
            y += row_h;
        }
    }

    // Thin scroll bar thumb (#5C5C5C) when list overflows (DESIGN.md §3).
    if max_scroll > 0.5 {
        let thumb_h = ((list_h / total_content_h) * list_h).max(28.0 * s);
        let thumb_y = list_y + (scroll / max_scroll) * (list_h - thumb_h);
        let sb_w = 4.0 * s;
        fill_rounded(
            &rt,
            brush,
            HitRect::new(w - sb_w - 2.0 * s, thumb_y, sb_w, thumb_h),
            sb_w * 0.5,
            colors::SWITCH_OFF,
            1.0,
        );
    }

    unsafe { rt.PopAxisAlignedClip() };

    if st.picker_open {
        let row_h = 44.0 * s;
        let ph = st.playlists.len() as f32 * row_h + 8.0 * s;
        let below = HitRect::new(0.0, header_h, w, (h - header_h).max(1.0));
        let pr = HitRect::new(
            8.0 * s,
            header_h + 4.0 * s - st.picker_scroll,
            (w - 16.0 * s).max(1.0),
            ph,
        );
        unsafe {
            rt.PushAxisAlignedClip(
                &rect_f(below.x, below.y, below.w, below.h),
                D2D1_ANTIALIAS_MODE_PER_PRIMITIVE,
            );
        }
        fill_rounded(&rt, brush, pr, 10.0 * s, colors::PANEL, 1.0);
        draw_rounded_outline(&rt, brush, pr, 10.0 * s, colors::DIVIDER, 1.0, line_h);
        for (idx, pl) in st.playlists.iter().enumerate() {
            let rr = HitRect::new(
                pr.x + 4.0 * s,
                pr.y + 4.0 * s + idx as f32 * row_h,
                pr.w - 8.0 * s,
                row_h,
            );
            if st.hover_hit == Some(PanelHit::PickerItem(idx)) {
                fill_rounded(&rt, brush, rr, 8.0 * s, colors::ROW_ACTIVE, 1.0);
            }
            if let Some(ref tf) = font_15 {
                d2d.draw_text(
                    &rt,
                    brush,
                    &pl.name,
                    tf,
                    rect_f(rr.x + 12.0 * s, rr.y, (rr.w - 24.0 * s).max(1.0), rr.h),
                    hex_color(
                        if idx == st.active_idx {
                            colors::ACCENT
                        } else {
                            colors::TEXT_1
                        },
                        1.0,
                    ),
                    false,
                );
            }
            if let Some(rect) = intersect_rect(rr, below) {
                hits.push(HitZone {
                    rect,
                    id: PanelHit::PickerItem(idx),
                });
            }
        }
        unsafe { rt.PopAxisAlignedClip() };
    }

    if st.compact {
        let _ = surface.end_draw();
        return max_scroll;
    }

    if st.add_menu_open {
        let row_h = 44.0 * s;
        let rows = [
            (st.s.select_files, PanelHit::AddSelectFiles),
            (st.s.add_folder, PanelHit::AddFolder),
            (st.s.new_playlist, PanelHit::AddNewPlaylist),
        ];
        let mh = row_h * rows.len() as f32 + 8.0 * s;
        let mr = HitRect::new(
            8.0 * s,
            h - footer_h - mh - 4.0 * s,
            (w - 16.0 * s).max(1.0),
            mh,
        );
        fill_rounded(&rt, brush, mr, 10.0 * s, colors::PANEL, 1.0);
        draw_rounded_outline(&rt, brush, mr, 10.0 * s, colors::DIVIDER, 1.0, line_h);
        for (i, (label, id)) in rows.iter().enumerate() {
            let rr = HitRect::new(
                mr.x + 4.0 * s,
                mr.y + 4.0 * s + i as f32 * row_h,
                mr.w - 8.0 * s,
                row_h,
            );
            if st.hover_hit == Some(*id) {
                fill_rounded(&rt, brush, rr, 8.0 * s, colors::ROW_ACTIVE, 1.0);
            }
            if let Some(ref tf) = font_15 {
                d2d.draw_text(
                    &rt,
                    brush,
                    label,
                    tf,
                    rect_f(rr.x + 12.0 * s, rr.y, (rr.w - 24.0 * s).max(1.0), rr.h),
                    hex_color(colors::TEXT_1, 1.0),
                    false,
                );
            }
            hits.push(HitZone { rect: rr, id: *id });
        }
    }

    let fy = h - footer_h;
    fill_rect(
        &rt,
        brush,
        HitRect::new(0.0, snap_px(fy), w, line_h),
        colors::DIVIDER,
        1.0,
    );
    let add_r = HitRect::new(4.0 * s, fy + 4.0 * s, 96.0 * s, 44.0 * s);
    if st.hover_hit == Some(PanelHit::AddButton) {
        fill_rounded(&rt, brush, add_r, 8.0 * s, colors::ROW_ACTIVE, 1.0);
    }
    unsafe {
        brush.SetColor(&hex_color(colors::TEXT_1, 1.0));
    }
    draw_icon(
        &d2d.factory,
        &rt,
        brush,
        stroke,
        IconId::Plus,
        add_r.x + 20.0 * s,
        add_r.y + 22.0 * s,
        metrics::ICON_PANEL_PX * s,
    );
    if let Some(ref tf) = font_15 {
        d2d.draw_text(
            &rt,
            brush,
            st.s.add,
            tf,
            rect_f(add_r.x + 36.0 * s, add_r.y, 56.0 * s, 44.0 * s),
            hex_color(colors::TEXT_1, 1.0),
            false,
        );
    }
    hits.push(HitZone {
        rect: add_r,
        id: PanelHit::AddButton,
    });

    let is_now_playing = active.is_some_and(|p| p.is_now_playing);
    if is_now_playing {
        let sw_w = 34.0 * s;
        let sw_h = 20.0 * s;
        let sw_x = w - 12.0 * s - sw_w;
        let sw_y = fy + (footer_h - sw_h) * 0.5;
        let sw_r = HitRect::new(sw_x, sw_y, sw_w, sw_h);
        if let Some(ref tf_r) = font_15_r {
            d2d.draw_text(
                &rt,
                brush,
                st.s.auto,
                tf_r,
                rect_f(sw_x - 74.0 * s, fy, 66.0 * s, footer_h),
                hex_color(colors::TEXT_2, 1.0),
                false,
            );
        }
        fill_rounded(
            &rt,
            brush,
            sw_r,
            10.0 * s,
            if st.auto_playlist {
                colors::ACCENT
            } else {
                colors::SWITCH_OFF
            },
            1.0,
        );
        let knob_r = 6.0 * s;
        let knob_cx = if st.auto_playlist {
            sw_x + sw_w - 4.0 * s - knob_r
        } else {
            sw_x + 4.0 * s + knob_r
        };
        unsafe {
            brush.SetColor(&hex_color(
                if st.auto_playlist {
                    colors::SWITCH_KNOB_ON
                } else {
                    colors::WHITE
                },
                1.0,
            ));
            rt.FillEllipse(
                &D2D1_ELLIPSE {
                    point: D2D_POINT_2F {
                        x: knob_cx,
                        y: sw_y + sw_h * 0.5,
                    },
                    radiusX: knob_r,
                    radiusY: knob_r,
                },
                brush,
            );
        }
        hits.push(HitZone {
            rect: HitRect::new(sw_x - 72.0 * s, fy + 4.0 * s, sw_w + 76.0 * s, 44.0 * s),
            id: PanelHit::AutoSwitch,
        });
    } else {
        let ed_r = HitRect::new(w - 86.0 * s, fy + 4.0 * s, 78.0 * s, 44.0 * s);
        if st.hover_hit == Some(PanelHit::EditDone) {
            fill_rounded(&rt, brush, ed_r, 8.0 * s, colors::ROW_ACTIVE, 1.0);
        }
        if let Some(ref tf_r) = font_15_r {
            d2d.draw_text(
                &rt,
                brush,
                if st.edit_mode { st.s.done } else { st.s.edit },
                tf_r,
                rect_f(ed_r.x, ed_r.y, ed_r.w - 8.0 * s, ed_r.h),
                hex_color(
                    if st.edit_mode {
                        colors::ACCENT
                    } else {
                        colors::TEXT_1
                    },
                    1.0,
                ),
                false,
            );
        }
        hits.push(HitZone {
            rect: ed_r,
            id: PanelHit::EditDone,
        });
    }

    let _ = surface.end_draw();
    max_scroll
}
