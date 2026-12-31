use std::fs;
use std::path::{Path, PathBuf};

/// One-shot, non-recursive scan of `media_path`'s parent directory for matching sidecar subtitles.
/// Matches exact stem (`Movie.srt`) or stem followed by `.`, `_`, `-`, or space (`Movie.en.srt`, `Movie.am.ass`).
/// Returns results sorted naturally. Never panics on missing folders or Unicode paths.
pub fn find_sidecar_subtitles(media_path: &Path) -> Vec<PathBuf> {
    let Some(parent) = media_path.parent() else {
        return Vec::new();
    };
    let Some(media_stem) = media_path.file_stem() else {
        return Vec::new();
    };
    let media_stem_lower = media_stem.to_string_lossy().to_lowercase();
    if media_stem_lower.is_empty() {
        return Vec::new();
    }

    let Ok(entries) = fs::read_dir(parent) else {
        return Vec::new();
    };

    let mut found = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() || !util::is_subtitle_path(&path) {
            continue;
        }
        let Some(sub_stem) = path.file_stem() else {
            continue;
        };
        let sub_stem_lower = sub_stem.to_string_lossy().to_lowercase();
        if let Some(rest) = sub_stem_lower.strip_prefix(&media_stem_lower)
            && (rest.is_empty() || matches!(rest.chars().next(), Some('.' | '_' | '-' | ' ')))
        {
            found.push(path);
        }
    }

    found.sort_by(|a, b| {
        let an = a
            .file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        let bn = b
            .file_name()
            .map(|s| s.to_string_lossy())
            .unwrap_or_default();
        util::natural_cmp(&an, &bn)
    });
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    fn temp_dir(label: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "vp_lib_subs_test_{label}_{}_{}",
            std::process::id(),
            n
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn finds_matching_sidecars_and_ignores_unrelated() {
        let dir = temp_dir("match");
        let files = [
            "Movie.mp4",
            "Movie.srt",
            "Movie.en.srt",
            "Movie.am.ass",
            "Movie.English.vtt",
            "Movie_ko.ssa",
            "Movie-fr.sub",
            "Movie 2.idx",
            "Movie2.srt",
            "Other.srt",
            "Movie.txt",
        ];
        for name in files {
            fs::write(dir.join(name), b"sub").unwrap();
        }

        let found = find_sidecar_subtitles(&dir.join("Movie.mp4"));
        let names: Vec<String> = found
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            names,
            vec![
                "Movie 2.idx",
                "Movie-fr.sub",
                "Movie.am.ass",
                "Movie.en.srt",
                "Movie.English.vtt",
                "Movie.srt",
                "Movie_ko.ssa",
            ]
        );

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn unicode_and_missing_folder_safe() {
        let dir = temp_dir("unicode");
        fs::write(dir.join("አማርኛ ፊልም.mkv"), b"v").unwrap();
        fs::write(dir.join("አማርኛ ፊልም.am.srt"), b"s").unwrap();
        fs::write(dir.join("አማርኛ ፊልም.en.vtt"), b"s").unwrap();
        fs::write(dir.join("Ep 1.mp4"), b"v").unwrap();
        fs::write(dir.join("Ep 10.srt"), b"s").unwrap();

        let am = find_sidecar_subtitles(&dir.join("አማርኛ ፊልም.mkv"));
        assert_eq!(am.len(), 2);

        let ep1 = find_sidecar_subtitles(&dir.join("Ep 1.mp4"));
        assert!(ep1.is_empty());

        let missing = find_sidecar_subtitles(&dir.join("no_such_dir").join("a.mp4"));
        assert!(missing.is_empty());

        let _ = fs::remove_dir_all(&dir);
    }
}
