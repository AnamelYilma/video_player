use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use contracts::{MediaKind, Playlist, PlaylistItem, RepeatMode, ResumeEntry};

use crate::store::{LibraryData, normalize_path_key};

pub const NOW_PLAYING_ID: &str = "now_playing";

const FINISHED_REMAINING_SECS: f64 = 15.0;
const FINISHED_RATIO: f64 = 0.95;
const MIN_RESUME_SECS: f64 = 3.0;

pub struct Library {
    pub now_playing: Playlist,
    pub user_playlists: Vec<Playlist>,
    pub active_playlist_id: String,
    pub current_index: Option<usize>,
    pub resume: HashMap<String, ResumeEntry>,
    shuffle_order: Vec<usize>,
    manual_paths: HashSet<String>,
    auto_anchor: Option<PathBuf>,
    rng_state: u64,
}

impl Default for Library {
    fn default() -> Self {
        Self::new()
    }
}

impl Library {
    pub fn new() -> Self {
        Self::from_data(LibraryData::default())
    }

    pub fn from_data(data: LibraryData) -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15)
            | 1;
        Self {
            now_playing: Playlist {
                id: NOW_PLAYING_ID.to_string(),
                name: "Now playing".to_string(),
                is_now_playing: true,
                items: Vec::new(),
            },
            user_playlists: data.user_playlists,
            active_playlist_id: NOW_PLAYING_ID.to_string(),
            current_index: None,
            resume: data.resume,
            shuffle_order: Vec::new(),
            manual_paths: HashSet::new(),
            auto_anchor: None,
            rng_state: seed,
        }
    }

    pub fn to_data(&self) -> LibraryData {
        LibraryData {
            resume: self.resume.clone(),
            user_playlists: self.user_playlists.clone(),
        }
    }

    pub fn open_file(&mut self, path: &Path, auto_playlist: bool) {
        self.manual_paths.clear();
        self.auto_anchor = Some(path.to_path_buf());
        self.active_playlist_id = NOW_PLAYING_ID.to_string();

        let items = if auto_playlist {
            collect_series_items(path)
        } else {
            vec![make_item_any(path)]
        };

        let target_key = normalize_path_key(path);
        self.current_index = items
            .iter()
            .position(|it| normalize_path_key(&it.path) == target_key)
            .or(if items.is_empty() { None } else { Some(0) });
        self.now_playing.items = items;
        self.rebuild_shuffle();
    }

    /// Toggle Auto playlist grouping for `Now playing` while preserving manually added files (`LST-3`).
    pub fn set_auto_playlist(&mut self, enabled: bool) {
        if self.auto_anchor.is_some()
            && !enabled
            && self.active_playlist_id == NOW_PLAYING_ID
            && let Some(pos) = self.current_index
            && let Some(cur) = self.now_playing.items.get(pos)
        {
            self.auto_anchor = Some(cur.path.clone());
        }
        let Some(anchor) = self.auto_anchor.clone() else {
            return;
        };

        let prev_path_key = self
            .current_item()
            .filter(|_| self.active_playlist_id == NOW_PLAYING_ID)
            .map(|it| normalize_path_key(&it.path));

        let existing_manual: Vec<PlaylistItem> = self
            .now_playing
            .items
            .iter()
            .filter(|it| self.manual_paths.contains(&normalize_path_key(&it.path)))
            .cloned()
            .collect();

        let mut new_items = Vec::new();
        let mut seen = HashSet::new();

        let base = if enabled {
            collect_series_items(&anchor)
        } else {
            vec![make_item_any(&anchor)]
        };
        for item in base {
            let key = normalize_path_key(&item.path);
            if seen.insert(key) {
                new_items.push(item);
            }
        }

        for item in existing_manual {
            let key = normalize_path_key(&item.path);
            if seen.insert(key) {
                new_items.push(item);
            }
        }

        self.now_playing.items = new_items;
        if self.active_playlist_id == NOW_PLAYING_ID {
            self.current_index = prev_path_key
                .and_then(|k| {
                    self.now_playing
                        .items
                        .iter()
                        .position(|it| normalize_path_key(&it.path) == k)
                })
                .or(if self.now_playing.items.is_empty() {
                    None
                } else {
                    Some(0)
                });
            self.rebuild_shuffle();
        }
    }

    pub fn open_folder(&mut self, dir: &Path) {
        self.manual_paths.clear();
        self.auto_anchor = None;
        self.active_playlist_id = NOW_PLAYING_ID.to_string();

        let items = scan_folder_media(dir);
        self.current_index = if items.is_empty() { None } else { Some(0) };
        self.now_playing.items = items;
        self.rebuild_shuffle();
    }

    /// Add files to `playlist_id`, deduplicating by normalized path. Returns count added.
    pub fn add_files(&mut self, playlist_id: &str, paths: &[PathBuf]) -> usize {
        let is_now_playing = playlist_id == NOW_PLAYING_ID;
        let is_active = self.active_playlist_id == playlist_id;

        let Some(pl) = self.playlist_mut(playlist_id) else {
            return 0;
        };

        let mut seen: HashSet<String> = pl
            .items
            .iter()
            .map(|it| normalize_path_key(&it.path))
            .collect();

        let mut added = 0usize;
        let mut added_keys = Vec::new();
        for path in paths {
            let key = normalize_path_key(path);
            if seen.insert(key.clone()) {
                pl.items.push(make_item_any(path));
                added += 1;
                if is_now_playing {
                    added_keys.push(key);
                }
            }
        }

        if is_now_playing {
            for key in added_keys {
                self.manual_paths.insert(key);
            }
        }

        if added > 0 && is_active {
            if self.current_index.is_none() {
                self.current_index = Some(0);
            }
            self.rebuild_shuffle();
        }

        added
    }

    /// Scan `dir` (non-recursive) for media files, sort naturally, and append unique items.
    pub fn add_folder_to(&mut self, playlist_id: &str, dir: &Path) -> usize {
        let paths: Vec<PathBuf> = scan_folder_media(dir)
            .into_iter()
            .map(|it| it.path)
            .collect();
        self.add_files(playlist_id, &paths)
    }

    /// Create an empty playlist named `"<base_name> 2"`, `"<base_name> 3"`, ... (lowest unused >= 2).
    pub fn create_playlist(&mut self, base_name: &str) -> String {
        let base = if base_name.trim().is_empty() {
            "Playlist"
        } else {
            base_name.trim()
        };

        let existing_names: HashSet<String> = self
            .user_playlists
            .iter()
            .map(|pl| pl.name.to_lowercase())
            .collect();
        let mut n = 2u32;
        let name = loop {
            let candidate = format!("{base} {n}");
            if !existing_names.contains(&candidate.to_lowercase()) {
                break candidate;
            }
            n += 1;
        };

        let existing_ids: HashSet<&str> = self
            .user_playlists
            .iter()
            .map(|pl| pl.id.as_str())
            .collect();
        let mut id_num = 1u32;
        let id = loop {
            let candidate = format!("pl_{id_num}");
            if !existing_ids.contains(candidate.as_str()) {
                break candidate;
            }
            id_num += 1;
        };

        self.user_playlists.push(Playlist {
            id: id.clone(),
            name,
            is_now_playing: false,
            items: Vec::new(),
        });
        id
    }

    pub fn rename_playlist(&mut self, id: &str, new_name: &str) -> bool {
        let trimmed = new_name.trim();
        if trimmed.is_empty() || id == NOW_PLAYING_ID {
            return false;
        }
        let Some(pl) = self.user_playlists.iter_mut().find(|pl| pl.id == id) else {
            return false;
        };
        pl.name = trimmed.to_string();
        true
    }

    pub fn move_item_up(&mut self, playlist_id: &str, index: usize) -> bool {
        let is_active = self.active_playlist_id == playlist_id;
        let Some(pl) = self.playlist_mut(playlist_id) else {
            return false;
        };
        if index == 0 || index >= pl.items.len() {
            return false;
        }
        pl.items.swap(index - 1, index);

        if is_active {
            self.current_index = match self.current_index {
                Some(cur) if cur == index => Some(index - 1),
                Some(cur) if cur == index - 1 => Some(index),
                other => other,
            };
            for slot in &mut self.shuffle_order {
                if *slot == index {
                    *slot = index - 1;
                } else if *slot == index - 1 {
                    *slot = index;
                }
            }
        }
        true
    }

    /// Remove an item from the playlist without touching disk.
    pub fn remove_item(&mut self, playlist_id: &str, index: usize) -> bool {
        let is_now_playing = playlist_id == NOW_PLAYING_ID;
        let is_active = self.active_playlist_id == playlist_id;

        let removed_key = {
            let Some(pl) = self.playlist_mut(playlist_id) else {
                return false;
            };
            if index >= pl.items.len() {
                return false;
            }
            let item = pl.items.remove(index);
            let new_len = pl.items.len();
            if is_active {
                self.current_index = match self.current_index {
                    Some(_) if new_len == 0 => None,
                    Some(cur) if index < cur => Some(cur - 1),
                    Some(cur) if index == cur => Some(cur.min(new_len - 1)),
                    other => other,
                };
            }
            normalize_path_key(&item.path)
        };

        if is_now_playing {
            self.manual_paths.remove(&removed_key);
        }
        if is_active {
            self.rebuild_shuffle();
        }
        true
    }

    pub fn playlist(&self, id: &str) -> Option<&Playlist> {
        if id == NOW_PLAYING_ID {
            Some(&self.now_playing)
        } else {
            self.user_playlists.iter().find(|pl| pl.id == id)
        }
    }

    pub fn playlist_mut(&mut self, id: &str) -> Option<&mut Playlist> {
        if id == NOW_PLAYING_ID {
            Some(&mut self.now_playing)
        } else {
            self.user_playlists.iter_mut().find(|pl| pl.id == id)
        }
    }

    pub fn active_playlist(&self) -> &Playlist {
        self.playlist(&self.active_playlist_id)
            .unwrap_or(&self.now_playing)
    }

    pub fn current_item(&self) -> Option<&PlaylistItem> {
        let idx = self.current_index?;
        self.active_playlist().items.get(idx)
    }

    pub fn set_active_playlist(&mut self, id: &str, current_index: Option<usize>) -> bool {
        let Some(len) = self.playlist(id).map(|pl| pl.items.len()) else {
            return false;
        };
        self.active_playlist_id = id.to_string();
        self.current_index = current_index.filter(|&i| i < len);
        self.rebuild_shuffle();
        true
    }

    pub fn set_current_index(&mut self, index: Option<usize>) {
        let len = self.active_playlist().items.len();
        self.current_index = index.filter(|&i| i < len);
    }

    pub fn set_item_duration(&mut self, path: &Path, duration_secs: u64) {
        let key = normalize_path_key(path);
        for item in &mut self.now_playing.items {
            if normalize_path_key(&item.path) == key {
                item.duration_secs = Some(duration_secs);
            }
        }
        for pl in &mut self.user_playlists {
            for item in &mut pl.items {
                if normalize_path_key(&item.path) == key {
                    item.duration_secs = Some(duration_secs);
                }
            }
        }
    }

    pub fn rebuild_shuffle(&mut self) {
        let len = self.active_playlist().items.len();
        self.shuffle_order = (0..len).collect();
        if len <= 1 {
            return;
        }
        self.fisher_yates();
        if let Some(cur) = self.current_index
            && let Some(pos) = self.shuffle_order.iter().position(|&i| i == cur)
        {
            self.shuffle_order.swap(0, pos);
        }
    }

    pub fn next_index(&mut self, shuffle: bool, repeat: RepeatMode) -> Option<usize> {
        let len = self.active_playlist().items.len();
        if len == 0 {
            return None;
        }
        if repeat == RepeatMode::One {
            return Some(self.current_index.unwrap_or(0).min(len - 1));
        }

        if shuffle {
            if !self.shuffle_is_valid(len) {
                self.rebuild_shuffle();
            }
            let Some(cur) = self.current_index else {
                return Some(self.shuffle_order[0]);
            };
            let pos = self
                .shuffle_order
                .iter()
                .position(|&i| i == cur)
                .unwrap_or(0);
            if pos + 1 < len {
                return Some(self.shuffle_order[pos + 1]);
            }
            return match repeat {
                RepeatMode::All => {
                    self.fisher_yates();
                    if len > 1 && self.shuffle_order[0] == cur {
                        let swap_with = 1 + (self.next_rand() as usize % (len - 1));
                        self.shuffle_order.swap(0, swap_with);
                    }
                    Some(self.shuffle_order[0])
                }
                RepeatMode::Off => None,
                RepeatMode::One => unreachable!(),
            };
        }

        let Some(cur) = self.current_index else {
            return Some(0);
        };
        if cur + 1 < len {
            Some(cur + 1)
        } else if repeat == RepeatMode::All {
            Some(0)
        } else {
            None
        }
    }

    pub fn prev_index(&self, shuffle: bool, repeat: RepeatMode) -> Option<usize> {
        let len = self.active_playlist().items.len();
        if len == 0 {
            return None;
        }
        if repeat == RepeatMode::One {
            return Some(self.current_index.unwrap_or(0).min(len - 1));
        }

        if shuffle && self.shuffle_is_valid(len) {
            let Some(cur) = self.current_index else {
                return Some(self.shuffle_order[0]);
            };
            let pos = self
                .shuffle_order
                .iter()
                .position(|&i| i == cur)
                .unwrap_or(0);
            if pos > 0 {
                return Some(self.shuffle_order[pos - 1]);
            }
            return if repeat == RepeatMode::All {
                Some(self.shuffle_order[len - 1])
            } else {
                None
            };
        }

        let Some(cur) = self.current_index else {
            return Some(0);
        };
        if cur > 0 {
            Some(cur - 1)
        } else if repeat == RepeatMode::All {
            Some(len - 1)
        } else {
            None
        }
    }

    pub fn mark_resume(&mut self, path: &Path, pos_secs: f64, duration_secs: f64) {
        if !pos_secs.is_finite() || !duration_secs.is_finite() {
            return;
        }
        let pos = pos_secs.max(0.0);
        let dur = duration_secs.max(0.0);
        let key = normalize_path_key(path);

        let is_finished = dur > 0.0
            && ((dur > 30.0 && (dur - pos) <= FINISHED_REMAINING_SECS)
                || (pos / dur) >= FINISHED_RATIO);
        if is_finished {
            self.resume.insert(
                key,
                ResumeEntry {
                    position_secs: 0.0,
                    duration_secs: dur,
                    finished: true,
                },
            );
            return;
        }

        if pos < MIN_RESUME_SECS {
            return;
        }

        let clamped_pos = if dur > 0.0 { pos.min(dur) } else { pos };
        self.resume.insert(
            key,
            ResumeEntry {
                position_secs: clamped_pos,
                duration_secs: dur,
                finished: false,
            },
        );
    }

    pub fn resume_position(&self, path: &Path) -> f64 {
        let key = normalize_path_key(path);
        match self.resume.get(&key) {
            Some(entry) if !entry.finished && entry.position_secs.is_finite() => {
                entry.position_secs.max(0.0)
            }
            _ => 0.0,
        }
    }

    pub fn watch_progress(&self, path: &Path) -> Option<f32> {
        let key = normalize_path_key(path);
        let entry = self.resume.get(&key)?;
        if entry.finished {
            return Some(1.0);
        }
        if entry.duration_secs > 0.0 && entry.position_secs > 0.0 {
            Some((entry.position_secs / entry.duration_secs).clamp(0.0, 1.0) as f32)
        } else {
            None
        }
    }

    fn shuffle_is_valid(&self, len: usize) -> bool {
        if self.shuffle_order.len() != len {
            return false;
        }
        let mut seen = vec![false; len];
        for &idx in &self.shuffle_order {
            if idx >= len || seen[idx] {
                return false;
            }
            seen[idx] = true;
        }
        true
    }

    fn fisher_yates(&mut self) {
        let len = self.shuffle_order.len();
        for i in (1..len).rev() {
            let j = self.next_rand() as usize % (i + 1);
            self.shuffle_order.swap(i, j);
        }
    }

    fn next_rand(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.rng_state;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng_state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn make_item_any(path: &Path) -> PlaylistItem {
    PlaylistItem {
        path: path.to_path_buf(),
        name: util::display_name(path),
        kind: util::detect_media_kind(path).unwrap_or(MediaKind::Video),
        duration_secs: None,
    }
}

fn collect_series_items(target: &Path) -> Vec<PlaylistItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();

    if let Some(parent) = target.parent()
        && let Ok(entries) = fs::read_dir(parent)
    {
        for entry in entries.flatten() {
            let p = entry.path();
            if !p.is_file() {
                continue;
            }
            if util::detect_media_kind(&p).is_none() {
                continue;
            }
            if !util::same_series(target, &p) {
                continue;
            }
            let key = normalize_path_key(&p);
            if seen.insert(key) {
                items.push(make_item_any(&p));
            }
        }
    }

    let target_key = normalize_path_key(target);
    if seen.insert(target_key) {
        items.push(make_item_any(target));
    }

    items.sort_by(|a, b| util::natural_cmp(&a.name, &b.name));
    items
}

fn scan_folder_media(dir: &Path) -> Vec<PlaylistItem> {
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    let Ok(entries) = fs::read_dir(dir) else {
        return items;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let Some(kind) = util::detect_media_kind(&p) else {
            continue;
        };
        let key = normalize_path_key(&p);
        if seen.insert(key) {
            items.push(PlaylistItem {
                name: util::display_name(&p),
                path: p,
                kind,
                duration_secs: None,
            });
        }
    }
    items.sort_by(|a, b| util::natural_cmp(&a.name, &b.name));
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "vp_lib_pl_test_{label}_{}_{}",
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    fn item_names(pl: &Playlist) -> Vec<&str> {
        pl.items.iter().map(|i| i.name.as_str()).collect()
    }

    #[test]
    fn open_file_auto_groups_and_sorts_naturally() {
        let dir = temp_dir("auto");
        for name in [
            "Show Ep 10.mkv",
            "Show Ep 2.mkv",
            "Show Ep 1.mkv",
            "Other Movie.mp4",
            "Show Ep 1.srt",
            "notes.txt",
        ] {
            fs::write(dir.join(name), b"x").unwrap();
        }

        let mut lib = Library::new();
        lib.open_file(&dir.join("Show Ep 2.mkv"), true);
        assert_eq!(
            item_names(&lib.now_playing),
            vec!["Show Ep 1", "Show Ep 2", "Show Ep 10"]
        );
        assert_eq!(lib.current_index, Some(1));

        lib.open_file(&dir.join("Show Ep 2.mkv"), false);
        assert_eq!(item_names(&lib.now_playing), vec!["Show Ep 2"]);
        assert_eq!(lib.current_index, Some(0));

        // Empty series stem ("01.mkv") still selects itself.
        fs::write(dir.join("01.mkv"), b"x").unwrap();
        fs::write(dir.join("02.mkv"), b"x").unwrap();
        lib.open_file(&dir.join("01.mkv"), true);
        assert_eq!(item_names(&lib.now_playing), vec!["01"]);
        assert_eq!(lib.current_index, Some(0));

        // Missing file never crashes.
        lib.open_file(&dir.join("missing_dir").join("gone.mp4"), true);
        assert_eq!(item_names(&lib.now_playing), vec!["gone"]);
        assert_eq!(lib.current_index, Some(0));

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn toggle_auto_preserves_manual_items() {
        let dir = temp_dir("toggle");
        for name in ["Show Ep 1.mkv", "Show Ep 2.mkv", "Manual Extra.mp4"] {
            fs::write(dir.join(name), b"x").unwrap();
        }

        let mut lib = Library::new();
        lib.open_file(&dir.join("Show Ep 1.mkv"), true);
        assert_eq!(item_names(&lib.now_playing), vec!["Show Ep 1", "Show Ep 2"]);

        let added = lib.add_files(NOW_PLAYING_ID, &[dir.join("Manual Extra.mp4")]);
        assert_eq!(added, 1);

        lib.set_auto_playlist(false);
        assert_eq!(
            item_names(&lib.now_playing),
            vec!["Show Ep 1", "Manual Extra"]
        );

        lib.set_auto_playlist(true);
        assert_eq!(
            item_names(&lib.now_playing),
            vec!["Show Ep 1", "Show Ep 2", "Manual Extra"]
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn open_folder_and_deduplication() {
        let dir = temp_dir("folder");
        for name in ["Track 10.mp3", "Track 2.mp3", "Clip.mp4", "readme.txt"] {
            fs::write(dir.join(name), b"x").unwrap();
        }

        let mut lib = Library::new();
        lib.open_folder(&dir);
        assert_eq!(
            item_names(&lib.now_playing),
            vec!["Clip", "Track 2", "Track 10"]
        );
        assert_eq!(lib.current_index, Some(0));

        // Duplicate with different slash/case is ignored.
        let dup = PathBuf::from(dir.join("TRACK 2.MP3").to_string_lossy().replace('\\', "/"));
        assert_eq!(lib.add_files(NOW_PLAYING_ID, &[dup]), 0);
        assert_eq!(lib.now_playing.items.len(), 3);

        // open_folder sets no auto anchor, so toggling Auto keeps folder items.
        lib.set_auto_playlist(false);
        assert_eq!(lib.now_playing.items.len(), 3);

        let id = lib.create_playlist("Playlist");
        assert_eq!(lib.add_folder_to(&id, &dir), 3);
        assert_eq!(lib.add_folder_to(&id, &dir), 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_playlist_create_rename_move_remove() {
        let dir = temp_dir("custom");
        let f1 = dir.join("a.mp4");
        let f2 = dir.join("b.mp4");
        let f3 = dir.join("c.mp4");
        for f in [&f1, &f2, &f3] {
            fs::write(f, b"keep").unwrap();
        }

        let mut lib = Library::new();
        let id2 = lib.create_playlist("Playlist");
        let id3 = lib.create_playlist("Playlist");
        assert_eq!(lib.playlist(&id2).unwrap().name, "Playlist 2");
        assert_eq!(lib.playlist(&id3).unwrap().name, "Playlist 3");

        assert!(lib.rename_playlist(&id2, "Favorites"));
        assert!(!lib.rename_playlist(&id2, "   "));
        assert!(!lib.rename_playlist(NOW_PLAYING_ID, "Other"));
        assert_eq!(lib.playlist(&id2).unwrap().name, "Favorites");

        // Reuses lowest unused >= 2 after rename frees "Playlist 2".
        let id4 = lib.create_playlist("Playlist");
        assert_eq!(lib.playlist(&id4).unwrap().name, "Playlist 2");

        lib.add_files(&id2, &[f1.clone(), f2.clone(), f3.clone()]);
        assert!(lib.set_active_playlist(&id2, Some(2)));
        assert!(!lib.move_item_up(&id2, 0));
        assert!(lib.move_item_up(&id2, 2));
        assert_eq!(item_names(lib.playlist(&id2).unwrap()), vec!["a", "c", "b"]);
        assert_eq!(lib.current_index, Some(1));

        // Remove item does not delete file on disk.
        assert!(lib.remove_item(&id2, 1));
        assert_eq!(item_names(lib.playlist(&id2).unwrap()), vec!["a", "b"]);
        assert_eq!(lib.current_index, Some(1));
        assert!(f3.exists());

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn next_prev_repeat_and_shuffle_once() {
        let mut lib = Library::new();
        let paths: Vec<PathBuf> = (1..=5)
            .map(|i| PathBuf::from(format!("ep{i}.mp4")))
            .collect();
        lib.add_files(NOW_PLAYING_ID, &paths);
        lib.set_current_index(Some(0));

        // Sequential Repeat::Off
        assert_eq!(lib.next_index(false, RepeatMode::Off), Some(1));
        assert_eq!(lib.prev_index(false, RepeatMode::Off), None);
        lib.set_current_index(Some(4));
        assert_eq!(lib.next_index(false, RepeatMode::Off), None);
        assert_eq!(lib.next_index(false, RepeatMode::All), Some(0));

        // Repeat::One stays put
        lib.set_current_index(Some(2));
        assert_eq!(lib.next_index(false, RepeatMode::One), Some(2));
        assert_eq!(lib.prev_index(true, RepeatMode::One), Some(2));

        // Repeat::All prev wraps
        lib.set_current_index(Some(0));
        assert_eq!(lib.prev_index(false, RepeatMode::All), Some(4));

        // Shuffle visits every item exactly once before stopping (Repeat::Off)
        lib.rebuild_shuffle();
        let mut visited = vec![lib.current_index.unwrap()];
        while let Some(next) = lib.next_index(true, RepeatMode::Off) {
            visited.push(next);
            lib.set_current_index(Some(next));
        }
        assert_eq!(visited.len(), 5);
        visited.sort();
        assert_eq!(visited, vec![0, 1, 2, 3, 4]);

        // Shuffle Repeat::All wraps to a different item than the just-finished one.
        let last = lib.current_index.unwrap();
        let wrapped = lib.next_index(true, RepeatMode::All).unwrap();
        assert_ne!(wrapped, last);
    }

    #[test]
    fn resume_finished_and_watch_progress() {
        let mut lib = Library::new();
        let p = Path::new(r"C:\Videos\Film.mp4");

        assert_eq!(lib.resume_position(p), 0.0);
        assert_eq!(lib.watch_progress(p), None);

        // Ignore tiny early stop (< 3s).
        lib.mark_resume(p, 2.0, 1000.0);
        assert_eq!(lib.resume_position(p), 0.0);
        assert_eq!(lib.watch_progress(p), None);

        // Mid-playback saves position (case/slash insensitive lookup).
        lib.mark_resume(p, 250.0, 1000.0);
        let p_alt = Path::new("c:/videos/film.mp4");
        assert_eq!(lib.resume_position(p_alt), 250.0);
        assert_eq!(lib.watch_progress(p_alt), Some(0.25));

        // Near end (<= 15s remaining) marks finished and resets resume position to 0.
        lib.mark_resume(p, 990.0, 1000.0);
        assert_eq!(lib.resume_position(p), 0.0);
        assert_eq!(lib.watch_progress(p), Some(1.0));

        // >= 95% ratio on long video also marks finished even when > 15s left.
        let p2 = Path::new(r"C:\Videos\Long.mp4");
        lib.mark_resume(p2, 3500.0, 3600.0);
        assert_eq!(lib.resume_position(p2), 0.0);
        assert_eq!(lib.watch_progress(p2), Some(1.0));
    }
}
