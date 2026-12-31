use std::cmp::Ordering;
use std::path::Path;

use contracts::MediaKind;
use contracts::metrics::{SPEED_MAX, SPEED_MIN, SPEED_STEP};

const VIDEO_EXTS: &[&str] = &[
    "mp4", "mkv", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "ts", "m2ts", "3gp",
    "ogv",
];

const MUSIC_EXTS: &[&str] = &[
    "mp3", "flac", "wav", "m4a", "aac", "ogg", "opus", "wma", "alac", "aiff", "ape",
];

const SUBTITLE_EXTS: &[&str] = &["srt", "ass", "ssa", "vtt", "sub", "idx"];

/// Natural, case-insensitive (ASCII) comparison that handles Unicode safely.
/// Numeric runs are compared by value so `"Episode 2" < "Episode 10"`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();

    loop {
        match (ia.peek().copied(), ib.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ca), Some(cb)) if ca.is_ascii_digit() && cb.is_ascii_digit() => {
                let ord = cmp_digit_run(&mut ia, &mut ib);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(ca), Some(cb)) => {
                let la = ca.to_ascii_lowercase();
                let lb = cb.to_ascii_lowercase();
                match la.cmp(&lb) {
                    Ordering::Equal => {
                        ia.next();
                        ib.next();
                    }
                    ord => return ord,
                }
            }
        }
    }
}

fn cmp_digit_run(
    ia: &mut std::iter::Peekable<std::str::Chars<'_>>,
    ib: &mut std::iter::Peekable<std::str::Chars<'_>>,
) -> Ordering {
    let mut ra = 0usize;
    let mut rb = 0usize;
    let mut digits_a = Vec::new();
    let mut digits_b = Vec::new();

    while let Some(&c) = ia.peek() {
        if !c.is_ascii_digit() {
            break;
        }
        ia.next();
        ra += 1;
        if !digits_a.is_empty() || c != '0' {
            digits_a.push(c as u8);
        }
    }
    while let Some(&c) = ib.peek() {
        if !c.is_ascii_digit() {
            break;
        }
        ib.next();
        rb += 1;
        if !digits_b.is_empty() || c != '0' {
            digits_b.push(c as u8);
        }
    }

    digits_a
        .len()
        .cmp(&digits_b.len())
        .then_with(|| digits_a.cmp(&digits_b))
        .then_with(|| ra.cmp(&rb))
}

fn ext_lower(path: &Path) -> Option<String> {
    path.extension()?.to_str().map(|s| s.to_ascii_lowercase())
}

/// Detect whether `path` is a supported video or music file by extension.
pub fn detect_media_kind(path: &Path) -> Option<MediaKind> {
    let ext = ext_lower(path)?;
    if VIDEO_EXTS.contains(&ext.as_str()) {
        Some(MediaKind::Video)
    } else if MUSIC_EXTS.contains(&ext.as_str()) {
        Some(MediaKind::Music)
    } else {
        None
    }
}

/// Return true if `path` has a supported subtitle extension.
pub fn is_subtitle_path(path: &Path) -> bool {
    ext_lower(path).is_some_and(|ext| SUBTITLE_EXTS.contains(&ext.as_str()))
}

/// Extract a normalized series prefix from a filename for Auto playlist grouping.
pub fn series_stem(filename: &str) -> String {
    let without_ext = strip_extension(filename);
    let without_brackets = strip_brackets(without_ext);
    let normalized = without_brackets.replace(['.', '_'], " ");

    let mut tokens: Vec<&str> = normalized.split_whitespace().collect();
    if tokens.is_empty() {
        return String::new();
    }

    let mut cut = tokens.len();
    for i in 0..tokens.len() {
        let tok = tokens[i];
        let next = tokens.get(i + 1).copied();
        if is_episode_marker(tok, next) {
            cut = i;
            break;
        }
    }
    tokens.truncate(cut);

    while let Some(&last) = tokens.last() {
        if is_separator_token(last) || is_trailing_episode_num(last) {
            tokens.pop();
        } else {
            break;
        }
    }

    tokens.join(" ").to_lowercase()
}

/// Return true if two paths share a non-empty normalized series stem.
pub fn same_series(target: &Path, candidate: &Path) -> bool {
    let Some(t_name) = target.file_name().map(|s| s.to_string_lossy()) else {
        return false;
    };
    let Some(c_name) = candidate.file_name().map(|s| s.to_string_lossy()) else {
        return false;
    };
    let a = series_stem(&t_name);
    let b = series_stem(&c_name);
    !a.is_empty() && a == b
}

fn strip_extension(filename: &str) -> &str {
    let Some((base, ext)) = filename.rsplit_once('.') else {
        return filename;
    };
    if base.is_empty() {
        return filename;
    }
    let lower = ext.to_ascii_lowercase();
    let is_known = VIDEO_EXTS.contains(&lower.as_str())
        || MUSIC_EXTS.contains(&lower.as_str())
        || SUBTITLE_EXTS.contains(&lower.as_str());
    let looks_like_ext = !ext.is_empty()
        && ext.len() <= 5
        && ext.bytes().all(|b| b.is_ascii_alphanumeric())
        && ext.bytes().any(|b| b.is_ascii_alphabetic());
    if is_known || looks_like_ext {
        base
    } else {
        filename
    }
}

fn strip_brackets(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut square = 0usize;
    let mut paren = 0usize;

    for ch in s.chars() {
        match ch {
            '[' => {
                square += 1;
                out.push(' ');
            }
            ']' if square > 0 => {
                square -= 1;
                out.push(' ');
            }
            '(' => {
                paren += 1;
                out.push(' ');
            }
            ')' if paren > 0 => {
                paren -= 1;
                out.push(' ');
            }
            _ if square == 0 && paren == 0 => out.push(ch),
            _ => {}
        }
    }
    out
}

fn is_separator_token(tok: &str) -> bool {
    matches!(tok, "-" | "–" | "—" | ":" | "," | "|")
}

fn is_short_digits(s: &str) -> bool {
    !s.is_empty() && s.len() <= 3 && s.bytes().all(|b| b.is_ascii_digit())
}

fn is_trailing_episode_num(tok: &str) -> bool {
    if is_short_digits(tok) {
        return true;
    }
    // Match forms like "05v2"
    if let Some((num, ver)) = tok.split_once(['v', 'V']) {
        return is_short_digits(num) && !ver.is_empty() && ver.bytes().all(|b| b.is_ascii_digit());
    }
    false
}

fn is_season_episode(tok: &str) -> bool {
    let bytes = tok.as_bytes();
    if bytes.len() < 4 || !bytes[0].eq_ignore_ascii_case(&b's') {
        return false;
    }
    let mut i = 1;
    let s_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == s_start || i - s_start > 3 {
        return false;
    }
    if i >= bytes.len() || !bytes[i].eq_ignore_ascii_case(&b'e') {
        return false;
    }
    i += 1;
    let e_start = i;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == e_start || i - e_start > 3 {
        return false;
    }
    // Allow trailing multi-episode markers like S01E02E03
    while i < bytes.len() && bytes[i].eq_ignore_ascii_case(&b'e') {
        i += 1;
        let start = i;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            i += 1;
        }
        if i == start || i - start > 3 {
            return false;
        }
    }
    i == bytes.len()
}

fn is_season_only(tok: &str) -> bool {
    let bytes = tok.as_bytes();
    bytes.len() >= 2
        && bytes.len() <= 4
        && bytes[0].eq_ignore_ascii_case(&b's')
        && bytes[1..].iter().all(|b| b.is_ascii_digit())
}

fn is_ep_token(tok: &str) -> bool {
    let lower = tok.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("episode") {
        return is_short_digits(rest);
    }
    if let Some(rest) = lower.strip_prefix("ep") {
        return is_short_digits(rest);
    }
    false
}

fn is_episode_only(tok: &str) -> bool {
    let bytes = tok.as_bytes();
    bytes.len() >= 2
        && bytes.len() <= 4
        && bytes[0].eq_ignore_ascii_case(&b'e')
        && bytes[1..].iter().all(|b| b.is_ascii_digit())
}

fn is_episode_marker(tok: &str, next: Option<&str>) -> bool {
    if is_season_episode(tok) || is_ep_token(tok) {
        return true;
    }
    if is_season_only(tok) && next.is_some_and(is_episode_only) {
        return true;
    }
    let lower = tok.to_ascii_lowercase();
    if matches!(lower.as_str(), "ep" | "episode") && next.is_some_and(is_trailing_episode_num) {
        return true;
    }
    if is_separator_token(tok) && next.is_some_and(is_trailing_episode_num) {
        return true;
    }
    if let Some(rest) = tok.strip_prefix('-')
        && is_trailing_episode_num(rest)
    {
        return true;
    }
    false
}

/// Format seconds as `M:SS` / `MM:SS` under 1 hour, and `H:MM:SS` from 1 hour.
pub fn format_time(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

/// Format playback speed with the Unicode multiplication sign (e.g. `2.0×`).
pub fn format_speed(speed: f64) -> String {
    let s = if speed.abs() < 1e-9 { 0.0 } else { speed };
    format!("{s:.1}\u{00D7}")
}

/// Format volume percentage (e.g. `100%`).
pub fn format_volume(vol: i32) -> String {
    format!("{vol}%")
}

/// Format video light percentage (e.g. `100%`).
pub fn format_light(light: i32) -> String {
    format!("{light}%")
}

/// Step playback speed by `delta`, snapped to `SPEED_STEP` and clamped to `SPEED_MIN..=SPEED_MAX`.
pub fn step_speed(current: f64, delta: f64) -> f64 {
    let raw = current + delta;
    if !raw.is_finite() {
        return 1.0;
    }
    let snapped = (raw / SPEED_STEP).round() * SPEED_STEP;
    snapped.clamp(SPEED_MIN, SPEED_MAX)
}

/// Toggle playback speed with the `Z` shortcut.
/// Returns `(new_speed, new_last_non_one)`.
pub fn toggle_z_speed(current: f64, last_non_one: f64) -> (f64, f64) {
    if (current - 1.0).abs() < 0.01 {
        (last_non_one, last_non_one)
    } else {
        (1.0, current)
    }
}

/// Clean display file name without extension, preserving full Unicode.
pub fn display_name(path: &Path) -> String {
    if let Some(stem) = path.file_stem() {
        return stem.to_string_lossy().into_owned();
    }
    if let Some(name) = path.file_name() {
        return name.to_string_lossy().into_owned();
    }
    path.to_string_lossy().into_owned()
}

/// Deterministic 64-bit FNV-1a hex hash of the normalized lowercased path.
pub fn path_hash_hex(path: &Path) -> String {
    let norm = path.to_string_lossy().replace('\\', "/").to_lowercase();
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in norm.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Scale logical pixels for the given Windows DPI (96 DPI = 1.0x).
pub fn scale_px(logical: f32, dpi: u32) -> f32 {
    if dpi == 0 {
        logical
    } else {
        logical * (dpi as f32 / 96.0)
    }
}

/// Snap a pixel coordinate or size to the nearest whole pixel.
pub fn snap_px(v: f32) -> f32 {
    v.round()
}

fn lang_name(code: &str) -> Option<&'static str> {
    match code.trim().to_ascii_lowercase().as_str() {
        "en" | "eng" => Some("English"),
        "am" | "amh" => Some("Amharic"),
        "ko" | "kor" => Some("Korean"),
        "ja" | "jpn" => Some("Japanese"),
        "fr" | "fre" | "fra" => Some("French"),
        "es" | "spa" => Some("Spanish"),
        "de" | "ger" | "deu" => Some("German"),
        "it" | "ita" => Some("Italian"),
        "pt" | "por" => Some("Portuguese"),
        "ru" | "rus" => Some("Russian"),
        "zh" | "zho" | "chi" => Some("Chinese"),
        "ar" | "ara" => Some("Arabic"),
        "hi" | "hin" => Some("Hindi"),
        "tr" | "tur" => Some("Turkish"),
        "ti" | "tir" => Some("Tigrinya"),
        "om" | "orm" => Some("Oromo"),
        "und" => Some("Unknown"),
        _ => None,
    }
}

/// Compare two language codes ignoring ISO-639-1 vs ISO-639-2 aliases (`en` == `eng`, `ko` == `kor`).
pub fn lang_matches(a: &str, b: &str) -> bool {
    let a = a.trim();
    let b = b.trim();
    if a.eq_ignore_ascii_case(b) {
        return true;
    }
    matches!((lang_name(a), lang_name(b)), (Some(na), Some(nb)) if na == nb)
}

/// Format a friendly audio/subtitle track label, preferring a descriptive title.
pub fn format_lang_label(code: Option<&str>, title: Option<&str>) -> String {
    if let Some(t) = title.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(friendly) = lang_name(t) {
            return friendly.to_string();
        }
        return t.to_string();
    }
    if let Some(c) = code.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(friendly) = lang_name(c) {
            return friendly.to_string();
        }
        return c.to_ascii_uppercase();
    }
    "Unknown".to_string()
}

/// Compute aspect-ratio-locked window dimensions for pop-up `WM_SIZING`.
pub fn aspect_locked_size(w: i32, h: i32, aspect: f64, min_w: i32, by_height: bool) -> (i32, i32) {
    let min_w = min_w.max(1);
    if !aspect.is_finite() || aspect <= 0.0 {
        return (w.max(min_w), h.max(1));
    }
    let min_h = ((min_w as f64) / aspect).round().max(1.0) as i32;
    if by_height {
        let new_h = h.max(min_h);
        let new_w = ((new_h as f64) * aspect).round().max(min_w as f64) as i32;
        (new_w, new_h)
    } else {
        let new_w = w.max(min_w);
        let new_h = ((new_w as f64) / aspect).round().max(1.0) as i32;
        (new_w, new_h)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn natural_cmp_orders_numbers_and_unicode() {
        assert_eq!(natural_cmp("Episode 2", "Episode 10"), Ordering::Less);
        assert_eq!(natural_cmp("episode 2", "EPISODE 2"), Ordering::Equal);
        assert_eq!(natural_cmp("a01", "a1"), Ordering::Greater);
        assert_eq!(natural_cmp("a01", "a02"), Ordering::Less);
        assert_eq!(natural_cmp("ep1", "ep10"), Ordering::Less);
        assert_eq!(natural_cmp("አማርኛ 2", "አማርኛ 10"), Ordering::Less);
        assert_eq!(natural_cmp("드라마 2", "드라마 10"), Ordering::Less);
        assert_eq!(natural_cmp("alpha", "Beta"), Ordering::Less);
        assert_eq!(natural_cmp("", "a"), Ordering::Less);
        assert_eq!(natural_cmp("", ""), Ordering::Equal);
    }

    #[test]
    fn media_kind_detection() {
        for ext in [
            "mp4", "MKV", "avi", "mov", "wmv", "flv", "webm", "m4v", "mpg", "mpeg", "ts", "m2ts",
            "3gp", "ogv",
        ] {
            let p = PathBuf::from(format!("movie.{ext}"));
            assert_eq!(detect_media_kind(&p), Some(MediaKind::Video), "{ext}");
        }
        for ext in [
            "mp3", "FLAC", "wav", "m4a", "aac", "ogg", "opus", "wma", "alac", "aiff", "ape",
        ] {
            let p = PathBuf::from(format!("song.{ext}"));
            assert_eq!(detect_media_kind(&p), Some(MediaKind::Music), "{ext}");
        }
        assert_eq!(detect_media_kind(Path::new("notes.txt")), None);
        assert_eq!(detect_media_kind(Path::new("noext")), None);
    }

    #[test]
    fn subtitle_detection() {
        for ext in ["srt", "ASS", "ssa", "vtt", "sub", "idx"] {
            let p = PathBuf::from(format!("sub.{ext}"));
            assert!(is_subtitle_path(&p), "{ext}");
        }
        assert!(!is_subtitle_path(Path::new("movie.mp4")));
        assert!(!is_subtitle_path(Path::new("readme")));
    }

    #[test]
    fn series_stem_and_matching() {
        assert_eq!(series_stem("Show.Name.S01E02.1080p.mkv"), "show name");
        assert_eq!(series_stem("Show Name - s1e10 (HEVC).mp4"), "show name");
        assert_eq!(series_stem("Show Name EP03 [1080p].mkv"), "show name");
        assert_eq!(series_stem("Show Name Ep. 4.mkv"), "show name");
        assert_eq!(series_stem("Show Name Episode 12.mkv"), "show name");
        assert_eq!(
            series_stem("[Group] Show Name - 05 [720p].mkv"),
            "show name"
        );
        assert_eq!(series_stem("Show Name 05.mkv"), "show name");
        assert_eq!(series_stem("Spider-Man.S01E01.mkv"), "spider-man");
        assert_eq!(series_stem("Show S01 E02.mkv"), "show");
        assert_eq!(series_stem("01.mkv"), "");
        assert_eq!(series_stem("S01E01.mkv"), "");
        assert_eq!(series_stem("አማርኛ ክፍል 2.mp4"), "አማርኛ ክፍል");
        assert_eq!(series_stem("드라마 EP01.mkv"), "드라마");

        assert!(same_series(
            Path::new("C:/v/Show.S01E01.1080p.mkv"),
            Path::new("C:/v/Show.S01E02.720p.mkv")
        ));
        assert!(same_series(
            Path::new("Show Ep. 1.mp4"),
            Path::new("Show Episode 2.mp4")
        ));
        assert!(!same_series(
            Path::new("Movie.A.2024.mp4"),
            Path::new("Movie.B.2024.mp4")
        ));
        assert!(!same_series(
            Path::new("Show.S01E01.mkv"),
            Path::new("Other.S01E01.mkv")
        ));
        assert!(!same_series(Path::new("Up.mp4"), Path::new("Upper.mp4")));
        assert!(!same_series(Path::new("01.mp4"), Path::new("02.mp4")));
        assert!(!same_series(
            Path::new("S01E01.mkv"),
            Path::new("S01E02.mkv")
        ));
        assert!(!same_series(
            Path::new("Dune 1984.mp4"),
            Path::new("Dune 2021.mp4")
        ));
    }

    #[test]
    fn formatters() {
        assert_eq!(format_time(0), "0:00");
        assert_eq!(format_time(5), "0:05");
        assert_eq!(format_time(724), "12:04");
        assert_eq!(format_time(3599), "59:59");
        assert_eq!(format_time(3600), "1:00:00");
        assert_eq!(format_time(3723), "1:02:03");

        assert_eq!(format_speed(2.0), "2.0×");
        assert_eq!(format_speed(1.0), "1.0×");
        assert_eq!(format_speed(0.5), "0.5×");
        assert_eq!(format_speed(1.5), "1.5×");
        assert_eq!(format_speed(4.0), "4.0×");
        assert_eq!(format_speed(-0.0), "0.0×");

        assert_eq!(format_volume(100), "100%");
        assert_eq!(format_volume(120), "120%");
        assert_eq!(format_light(100), "100%");
        assert_eq!(format_light(140), "140%");
    }

    #[test]
    fn speed_helpers() {
        assert_eq!(step_speed(1.0, 0.5), 1.5);
        assert_eq!(step_speed(1.0, -0.5), 0.5);
        assert_eq!(step_speed(0.5, -0.5), 0.5);
        assert_eq!(step_speed(4.0, 0.5), 4.5);
        assert_eq!(step_speed(8.0, 0.5), 8.0);
        assert_eq!(step_speed(1.2, 0.5), 1.5);

        assert_eq!(toggle_z_speed(1.0, 2.0), (2.0, 2.0));
        assert_eq!(toggle_z_speed(2.0, 1.5), (1.0, 2.0));
        assert_eq!(toggle_z_speed(1.5, 2.0), (1.0, 1.5));
        assert_eq!(toggle_z_speed(1.005, 2.5), (2.5, 2.5));
    }

    #[test]
    fn display_name_and_hash() {
        assert_eq!(display_name(Path::new("C:/v/My Movie.mp4")), "My Movie");
        assert_eq!(display_name(Path::new("C:/v/አማርኛ ፊልም.mkv")), "አማርኛ ፊልም");
        assert_eq!(
            display_name(Path::new("C:/v/한국어 영화.mp4")),
            "한국어 영화"
        );

        let h1 = path_hash_hex(Path::new("C:\\Videos\\Movie.MP4"));
        let h2 = path_hash_hex(Path::new("c:/videos/movie.mp4"));
        let h3 = path_hash_hex(Path::new("c:/videos/other.mp4"));
        assert_eq!(h1.len(), 16);
        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }

    #[test]
    fn dpi_helpers() {
        assert_eq!(scale_px(10.0, 96), 10.0);
        assert_eq!(scale_px(10.0, 192), 20.0);
        assert_eq!(scale_px(10.0, 144), 15.0);
        assert_eq!(scale_px(10.0, 0), 10.0);
        assert_eq!(snap_px(10.4), 10.0);
        assert_eq!(snap_px(10.6), 11.0);
    }

    #[test]
    fn lang_labels() {
        assert_eq!(format_lang_label(Some("eng"), None), "English");
        assert_eq!(format_lang_label(Some("en"), None), "English");
        assert_eq!(format_lang_label(Some("kor"), None), "Korean");
        assert_eq!(format_lang_label(Some("amh"), None), "Amharic");
        assert_eq!(format_lang_label(Some("jpn"), None), "Japanese");
        assert_eq!(format_lang_label(Some("xyz"), None), "XYZ");
        assert_eq!(
            format_lang_label(Some("eng"), Some("Director's Cut")),
            "Director's Cut"
        );
        assert_eq!(format_lang_label(Some("eng"), Some("   ")), "English");
        assert_eq!(format_lang_label(None, Some("eng")), "English");
        assert_eq!(format_lang_label(None, None), "Unknown");
    }

    #[test]
    fn aspect_lock() {
        let aspect = 16.0 / 9.0;
        assert_eq!(aspect_locked_size(480, 100, aspect, 320, false), (480, 270));
        assert_eq!(aspect_locked_size(100, 100, aspect, 320, false), (320, 180));
        assert_eq!(aspect_locked_size(100, 270, aspect, 320, true), (480, 270));
        assert_eq!(aspect_locked_size(100, 50, aspect, 320, true), (320, 180));
        assert_eq!(aspect_locked_size(200, 100, 0.0, 320, false), (320, 100));
    }
}
