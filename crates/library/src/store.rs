use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use contracts::metrics::{
    LIGHT_MAX, LIGHT_MIN, SPEED_MAX, SPEED_MIN, SUB_OPACITY_MIN, SUB_SIZE_MAX, SUB_SIZE_MIN,
    VOLUME_MAX, VOLUME_MIN,
};
use contracts::{
    Language, MediaKind, Playlist, PlaylistItem, RepeatMode, ResumeEntry, Settings, WindowRect,
};

use crate::json::Json;

const APP_DIR_NAME: &str = "video-player";
const SETTINGS_FILE: &str = "settings.json";
const LIBRARY_FILE: &str = "library.json";

/// Persistent library payload stored in `library.json`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LibraryData {
    pub resume: HashMap<String, ResumeEntry>,
    pub user_playlists: Vec<Playlist>,
}

/// `%LOCALAPPDATA%\video-player\`
pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .or_else(|| std::env::var_os("APPDATA"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(APP_DIR_NAME)
}

/// `%LOCALAPPDATA%\video-player\thumbnails\`
pub fn thumbnails_dir() -> PathBuf {
    data_dir().join("thumbnails")
}

/// Compiled picture shaders, kept by mpv. Without them each start compiles them again (0.7 s).
pub fn shader_cache_dir() -> PathBuf {
    data_dir().join("shaders")
}

pub fn settings_path() -> PathBuf {
    data_dir().join(SETTINGS_FILE)
}

pub fn library_path() -> PathBuf {
    data_dir().join(LIBRARY_FILE)
}

/// Normalize a path into a case-insensitive key for deduplication and resume lookup.
pub fn normalize_path_key(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let stripped = if let Some(rest) = raw.strip_prefix(r"\\?\UNC\") {
        return format!(r"\\{}", rest.replace('/', "\\")).to_lowercase();
    } else if let Some(rest) = raw.strip_prefix(r"\\?\") {
        let bytes = rest.as_bytes();
        if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
            rest
        } else {
            &raw
        }
    } else {
        &raw
    };
    let mut normalized = stripped.replace('/', "\\");
    while normalized.len() > 3 && normalized.ends_with('\\') {
        normalized.pop();
    }
    normalized.to_lowercase()
}

/// Atomically write `bytes` to `path` via `<file>.tmp` -> `sync_all()` -> `rename()`.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let mut tmp_name = path.as_os_str().to_os_string();
    tmp_name.push(format!(".{}.tmp", std::process::id()));
    let tmp_path = PathBuf::from(tmp_name);

    {
        let mut file = File::create(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }

    let mut last_err = None;
    for attempt in 0..4 {
        match fs::rename(&tmp_path, path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == io::ErrorKind::PermissionDenied && attempt < 3 => {
                last_err = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(15));
            }
            Err(e) => {
                last_err = Some(e);
                break;
            }
        }
    }
    let _ = fs::remove_file(&tmp_path);
    Err(last_err.unwrap_or_else(|| io::Error::other("rename failed")))
}

pub fn load_settings() -> Settings {
    load_settings_from(&settings_path())
}

pub fn save_settings(settings: &Settings) -> io::Result<()> {
    save_settings_to(&settings_path(), settings)
}

pub fn load_settings_from(path: &Path) -> Settings {
    let Ok(text) = fs::read_to_string(path) else {
        return Settings::default();
    };
    let Ok(json) = Json::parse(&text) else {
        return Settings::default();
    };
    settings_from_json(&json)
}

pub fn save_settings_to(path: &Path, settings: &Settings) -> io::Result<()> {
    let json = settings_to_json(settings);
    let content = json.to_json_pretty();
    atomic_write(path, content.as_bytes())
}

pub fn load_library() -> LibraryData {
    load_library_from(&library_path())
}

pub fn save_library(data: &LibraryData) -> io::Result<()> {
    save_library_to(&library_path(), data)
}

pub fn load_library_from(path: &Path) -> LibraryData {
    let Ok(text) = fs::read_to_string(path) else {
        return LibraryData::default();
    };
    let Ok(json) = Json::parse(&text) else {
        return LibraryData::default();
    };
    library_from_json(&json)
}

pub fn save_library_to(path: &Path, data: &LibraryData) -> io::Result<()> {
    let json = library_to_json(data);
    let content = json.to_json_pretty();
    atomic_write(path, content.as_bytes())
}

fn opt_str(s: &Option<String>) -> Json {
    match s {
        Some(v) => Json::Str(v.clone()),
        None => Json::Null,
    }
}

fn rect_to_json(rect: &WindowRect) -> Json {
    let mut m = BTreeMap::new();
    m.insert("x".into(), Json::Int(rect.x as i64));
    m.insert("y".into(), Json::Int(rect.y as i64));
    m.insert("width".into(), Json::Int(rect.width as i64));
    m.insert("height".into(), Json::Int(rect.height as i64));
    Json::Object(m)
}

fn rect_from_json(json: &Json) -> Option<WindowRect> {
    let x = json.get("x")?.as_i64()? as i32;
    let y = json.get("y")?.as_i64()? as i32;
    let width = json.get("width")?.as_i64()? as i32;
    let height = json.get("height")?.as_i64()? as i32;
    if width <= 0 || height <= 0 {
        return None;
    }
    Some(WindowRect {
        x,
        y,
        width,
        height,
    })
}

fn settings_to_json(s: &Settings) -> Json {
    let mut m = BTreeMap::new();
    m.insert("version".into(), Json::Int(1));
    m.insert("volume".into(), Json::Int(s.volume as i64));
    m.insert("muted".into(), Json::Bool(s.muted));
    m.insert("speed".into(), Json::Float(s.speed));
    m.insert(
        "last_non_one_speed".into(),
        Json::Float(s.last_non_one_speed),
    );
    m.insert(
        "preferred_audio_lang".into(),
        opt_str(&s.preferred_audio_lang),
    );
    m.insert("video_light".into(), Json::Int(s.video_light as i64));
    m.insert("sub_size_percent".into(), Json::Int(s.sub_size as i64));
    m.insert("sub_height".into(), Json::Int(s.sub_position as i64));
    m.insert("sub_text_color".into(), Json::Int(s.sub_color as i64));
    m.insert("sub_text_opacity".into(), Json::Int(s.sub_opacity as i64));
    m.insert("sub_back_color".into(), Json::Int(s.sub_back_color as i64));
    m.insert(
        "sub_back_opacity".into(),
        Json::Int(s.sub_back_opacity as i64),
    );
    m.insert("auto_playlist".into(), Json::Bool(s.auto_playlist));
    m.insert("shuffle".into(), Json::Bool(s.shuffle));
    m.insert(
        "repeat".into(),
        Json::Str(
            match s.repeat {
                RepeatMode::Off => "off",
                RepeatMode::One => "one",
                RepeatMode::All => "all",
            }
            .into(),
        ),
    );
    m.insert("play_next".into(), Json::Bool(s.play_next));
    m.insert(
        "popup_rect".into(),
        s.popup_rect.as_ref().map_or(Json::Null, rect_to_json),
    );
    m.insert(
        "main_rect".into(),
        s.main_rect.as_ref().map_or(Json::Null, rect_to_json),
    );
    m.insert("main_maximized".into(), Json::Bool(s.main_maximized));
    m.insert(
        "language_override".into(),
        match s.language_override {
            Some(Language::English) => Json::Str("en".into()),
            Some(Language::Amharic) => Json::Str("am".into()),
            None => Json::Null,
        },
    );
    Json::Object(m)
}

fn settings_from_json(json: &Json) -> Settings {
    let mut s = Settings::default();
    if let Some(v) = json.get("volume").and_then(Json::as_i64) {
        s.volume = (v as i32).clamp(VOLUME_MIN, VOLUME_MAX);
    }
    if let Some(v) = json.get("muted").and_then(Json::as_bool) {
        s.muted = v;
    }
    if let Some(v) = json.get("speed").and_then(Json::as_f64) {
        s.speed = v.clamp(SPEED_MIN, SPEED_MAX);
    }
    if let Some(v) = json.get("last_non_one_speed").and_then(Json::as_f64) {
        let clamped = v.clamp(SPEED_MIN, SPEED_MAX);
        s.last_non_one_speed = if (clamped - 1.0).abs() < 0.01 {
            2.0
        } else {
            clamped
        };
    }
    if let Some(v) = json.get("preferred_audio_lang") {
        s.preferred_audio_lang = v
            .as_str()
            .map(str::to_string)
            .filter(|l| !l.trim().is_empty());
    }
    if let Some(v) = json.get("video_light").and_then(Json::as_i64) {
        s.video_light = (v as i32).clamp(LIGHT_MIN, LIGHT_MAX);
    }
    let last_color = contracts::SUB_COLORS.len() as i64 - 1;
    for (key, field, min, max) in [
        (
            "sub_size_percent",
            &mut s.sub_size,
            SUB_SIZE_MIN as i64,
            SUB_SIZE_MAX as i64,
        ),
        ("sub_height", &mut s.sub_position, 0, 100),
        ("sub_text_color", &mut s.sub_color, 0, last_color),
        (
            "sub_text_opacity",
            &mut s.sub_opacity,
            SUB_OPACITY_MIN as i64,
            100,
        ),
        ("sub_back_color", &mut s.sub_back_color, 0, last_color),
        ("sub_back_opacity", &mut s.sub_back_opacity, 0, 100),
    ] {
        if let Some(v) = json.get(key).and_then(Json::as_i64) {
            *field = v.clamp(min, max) as i32;
        }
    }
    if let Some(v) = json.get("auto_playlist").and_then(Json::as_bool) {
        s.auto_playlist = v;
    }
    if let Some(v) = json.get("shuffle").and_then(Json::as_bool) {
        s.shuffle = v;
    }
    if let Some(v) = json.get("repeat").and_then(Json::as_str) {
        s.repeat = match v {
            "one" => RepeatMode::One,
            "all" => RepeatMode::All,
            _ => RepeatMode::Off,
        };
    }
    if let Some(v) = json.get("play_next").and_then(Json::as_bool) {
        s.play_next = v;
    }
    s.popup_rect = json.get("popup_rect").and_then(rect_from_json);
    s.main_rect = json.get("main_rect").and_then(rect_from_json);
    if let Some(v) = json.get("main_maximized").and_then(Json::as_bool) {
        s.main_maximized = v;
    }
    s.language_override = match json.get("language_override").and_then(Json::as_str) {
        Some("en") => Some(Language::English),
        Some("am") => Some(Language::Amharic),
        _ => None,
    };
    s
}

fn library_to_json(data: &LibraryData) -> Json {
    let mut resume_obj = BTreeMap::new();
    for (key, entry) in &data.resume {
        let mut e = BTreeMap::new();
        e.insert(
            "position_secs".into(),
            Json::Float(entry.position_secs.max(0.0)),
        );
        e.insert(
            "duration_secs".into(),
            Json::Float(entry.duration_secs.max(0.0)),
        );
        e.insert("finished".into(), Json::Bool(entry.finished));
        resume_obj.insert(key.clone(), Json::Object(e));
    }

    let playlists = data
        .user_playlists
        .iter()
        .filter(|pl| !pl.is_now_playing)
        .map(playlist_to_json)
        .collect();

    let mut root = BTreeMap::new();
    root.insert("version".into(), Json::Int(1));
    root.insert("resume".into(), Json::Object(resume_obj));
    root.insert("playlists".into(), Json::Array(playlists));
    Json::Object(root)
}

fn playlist_to_json(pl: &Playlist) -> Json {
    let items = pl
        .items
        .iter()
        .map(|item| {
            let mut m = BTreeMap::new();
            m.insert(
                "path".into(),
                Json::Str(item.path.to_string_lossy().into_owned()),
            );
            m.insert("name".into(), Json::Str(item.name.clone()));
            m.insert(
                "kind".into(),
                Json::Str(
                    match item.kind {
                        MediaKind::Video => "video",
                        MediaKind::Music => "music",
                    }
                    .into(),
                ),
            );
            m.insert(
                "duration_secs".into(),
                match item.duration_secs {
                    Some(d) => Json::Int(d as i64),
                    None => Json::Null,
                },
            );
            Json::Object(m)
        })
        .collect();

    let mut m = BTreeMap::new();
    m.insert("id".into(), Json::Str(pl.id.clone()));
    m.insert("name".into(), Json::Str(pl.name.clone()));
    m.insert("items".into(), Json::Array(items));
    Json::Object(m)
}

fn library_from_json(json: &Json) -> LibraryData {
    let mut data = LibraryData::default();

    if let Some(map) = json.get("resume").and_then(Json::as_object) {
        for (key, val) in map {
            let pos = val
                .get("position_secs")
                .and_then(Json::as_f64)
                .unwrap_or(0.0)
                .max(0.0);
            let dur = val
                .get("duration_secs")
                .and_then(Json::as_f64)
                .unwrap_or(0.0)
                .max(0.0);
            let finished = val.get("finished").and_then(Json::as_bool).unwrap_or(false);
            data.resume.insert(
                key.clone(),
                ResumeEntry {
                    position_secs: if finished { 0.0 } else { pos },
                    duration_secs: dur,
                    finished,
                },
            );
        }
    }

    if let Some(list) = json.get("playlists").and_then(Json::as_array) {
        for pl_json in list {
            if let Some(pl) = playlist_from_json(pl_json) {
                data.user_playlists.push(pl);
            }
        }
    }

    data
}

fn playlist_from_json(json: &Json) -> Option<Playlist> {
    let id = json.get("id")?.as_str()?.to_string();
    let name = json.get("name")?.as_str()?.to_string();
    if id.is_empty() || name.is_empty() || id == crate::playlist::NOW_PLAYING_ID {
        return None;
    }

    let mut items = Vec::new();
    if let Some(arr) = json.get("items").and_then(Json::as_array) {
        for item_json in arr {
            let Some(path_str) = item_json.get("path").and_then(Json::as_str) else {
                continue;
            };
            let path = PathBuf::from(path_str);
            let name = item_json
                .get("name")
                .and_then(Json::as_str)
                .map(str::to_string)
                .unwrap_or_else(|| util::display_name(&path));
            let kind = match item_json.get("kind").and_then(Json::as_str) {
                Some("music") => MediaKind::Music,
                Some("video") => MediaKind::Video,
                _ => util::detect_media_kind(&path).unwrap_or(MediaKind::Video),
            };
            let duration_secs = item_json
                .get("duration_secs")
                .and_then(Json::as_i64)
                .filter(|&d| d >= 0)
                .map(|d| d as u64);
            items.push(PlaylistItem {
                path,
                name,
                kind,
                duration_secs,
            });
        }
    }

    Some(Playlist {
        id,
        name,
        is_now_playing: false,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "vp_lib_store_test_{label}_{}_{}",
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn normalize_path_key_handles_windows_variants() {
        assert_eq!(
            normalize_path_key(Path::new(r"C:\Videos\አማርኛ.MP4")),
            normalize_path_key(Path::new("c:/videos/አማርኛ.mp4"))
        );
        assert_eq!(
            normalize_path_key(Path::new(r"\\?\C:\Videos\Show\")),
            r"c:\videos\show"
        );
        assert_eq!(normalize_path_key(Path::new(r"C:\")), r"c:\");
    }

    #[test]
    fn thumbnails_dir_location() {
        let dir = thumbnails_dir();
        assert!(dir.ends_with(Path::new("video-player").join("thumbnails")));
    }

    #[test]
    fn atomic_write_replaces_and_cleans_tmp() {
        let dir = temp_dir("atomic");
        let path = dir.join("nested").join("data.json");
        atomic_write(&path, b"first").expect("write first");
        assert_eq!(fs::read_to_string(&path).unwrap(), "first");

        atomic_write(&path, b"second-content").expect("write second");
        assert_eq!(fs::read_to_string(&path).unwrap(), "second-content");

        let mut tmp_name = path.as_os_str().to_os_string();
        tmp_name.push(".tmp");
        assert!(!PathBuf::from(tmp_name).exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn settings_round_trip_and_corruption_fallback() {
        let dir = temp_dir("settings");
        let path = dir.join("settings.json");

        assert_eq!(load_settings_from(&path), Settings::default());

        let settings = Settings {
            volume: 135,
            muted: true,
            speed: 2.5,
            last_non_one_speed: 1.5,
            preferred_audio_lang: Some("kor".into()),
            video_light: 140,
            auto_playlist: false,
            shuffle: true,
            repeat: RepeatMode::All,
            play_next: false,
            popup_rect: Some(WindowRect {
                x: 100,
                y: 200,
                width: 480,
                height: 270,
            }),
            main_maximized: true,
            main_rect: Some(WindowRect {
                x: 10,
                y: 20,
                width: 1280,
                height: 720,
            }),
            language_override: Some(Language::Amharic),
            sub_size: 150,
            sub_position: 100,
            sub_color: 1,
            sub_opacity: 70,
            sub_back_color: 3,
            sub_back_opacity: 35,
        };
        save_settings_to(&path, &settings).expect("save settings");
        assert_eq!(load_settings_from(&path), settings);

        for (text, background) in [(0, 65), (5, 0), (100, 100)] {
            let style = Settings {
                sub_opacity: text,
                sub_back_opacity: background,
                ..Settings::default()
            };
            save_settings_to(&path, &style).unwrap();
            assert_eq!(load_settings_from(&path), style);
        }

        fs::write(&path, b"{corrupt json").unwrap();
        assert_eq!(load_settings_from(&path), Settings::default());

        fs::write(
            &path,
            br#"{"volume":999,"speed":99.0,"video_light":10,"last_non_one_speed":1.0}"#,
        )
        .unwrap();
        let clamped = load_settings_from(&path);
        assert_eq!(clamped.volume, VOLUME_MAX);
        assert_eq!(clamped.speed, SPEED_MAX);
        assert_eq!(clamped.video_light, LIGHT_MIN);
        assert_eq!(clamped.last_non_one_speed, 2.0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn library_round_trip_and_corruption_fallback() {
        let dir = temp_dir("library");
        let path = dir.join("library.json");

        assert_eq!(load_library_from(&path), LibraryData::default());

        let mut data = LibraryData::default();
        data.resume.insert(
            normalize_path_key(Path::new(r"C:\Movies\አማርኛ.mp4")),
            ResumeEntry {
                position_secs: 120.5,
                duration_secs: 3600.0,
                finished: false,
            },
        );
        data.resume.insert(
            normalize_path_key(Path::new(r"C:\Movies\done.mp4")),
            ResumeEntry {
                position_secs: 500.0,
                duration_secs: 505.0,
                finished: true,
            },
        );
        data.user_playlists.push(Playlist {
            id: "pl_1".into(),
            name: "የእኔ ዝርዝር".into(),
            is_now_playing: false,
            items: vec![PlaylistItem {
                path: PathBuf::from(r"C:\Music\한국어.mp3"),
                name: "한국어".into(),
                kind: MediaKind::Music,
                duration_secs: Some(215),
            }],
        });
        data.user_playlists.push(Playlist {
            id: "now_playing".into(),
            name: "Now playing".into(),
            is_now_playing: true,
            items: Vec::new(),
        });

        save_library_to(&path, &data).expect("save library");
        let loaded = load_library_from(&path);
        assert_eq!(loaded.user_playlists.len(), 1);
        assert_eq!(loaded.user_playlists[0].name, "የእኔ ዝርዝር");
        assert_eq!(loaded.user_playlists[0].items[0].kind, MediaKind::Music);
        assert_eq!(loaded.user_playlists[0].items[0].duration_secs, Some(215));
        assert_eq!(
            loaded
                .resume
                .get(&normalize_path_key(Path::new(r"C:\Movies\done.mp4")))
                .unwrap()
                .position_secs,
            0.0
        );

        fs::write(&path, b"not json at all").unwrap();
        assert_eq!(load_library_from(&path), LibraryData::default());

        let _ = fs::remove_dir_all(&dir);
    }
}
