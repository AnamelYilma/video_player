use contracts::{Language, PopupOnTop, RepeatMode};
use windows::Win32::Globalization::GetUserDefaultUILanguage;

const LANG_AMHARIC: u16 = 0x5E;

/// UI text in one language. All strings are static and match DESIGN.md §13.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Strings {
    pub speed: &'static str,
    pub audio_language: &'static str,
    pub video_light: &'static str,
    pub picture: &'static str,
    pub picture_fit: &'static str,
    pub picture_fill: &'static str,
    pub picture_stretch: &'static str,
    pub subtitles: &'static str,
    pub sub_converting: &'static str,
    pub sub_failed: &'static str,
    pub sub_style: &'static str,
    pub sub_size: &'static str,
    pub sub_height: &'static str,
    pub sub_text: &'static str,
    pub sub_text_opacity: &'static str,
    pub sub_back: &'static str,
    pub sub_back_opacity: &'static str,
    pub shuffle: &'static str,
    pub repeat: &'static str,
    pub play_next: &'static str,
    pub off: &'static str,
    pub on: &'static str,
    pub one: &'static str,
    pub all: &'static str,
    pub add_file: &'static str,
    pub now_playing: &'static str,
    pub my_playlist: &'static str,
    pub add: &'static str,
    pub select_files: &'static str,
    pub add_folder: &'static str,
    pub new_playlist: &'static str,
    pub auto: &'static str,
    pub edit: &'static str,
    pub done: &'static str,
    pub nothing_here_yet: &'static str,
    pub or_drop_them_here: &'static str,
    pub on_top_while_playing: &'static str,
    pub always_on_top: &'static str,
    pub never_on_top: &'static str,
    pub cannot_play: &'static str,
    pub file_missing: &'static str,
    /// `{}` is the time.
    pub continue_from: &'static str,
    pub ok: &'static str,
    pub start_again: &'static str,

    // Tooltips and accessibility names.
    pub play: &'static str,
    pub pause: &'static str,
    pub next: &'static str,
    pub volume: &'static str,
    pub mute: &'static str,
    pub playlist: &'static str,
    pub popup: &'static str,
    pub more: &'static str,
    pub fullscreen: &'static str,
    pub exit_fullscreen: &'static str,
    pub window: &'static str,
    pub close: &'static str,
    pub back: &'static str,
    pub move_up: &'static str,
    pub remove: &'static str,
    pub default_playlist_prefix: &'static str,
    pub unknown_track: &'static str,
}

const ENGLISH: Strings = Strings {
    speed: "Speed",
    audio_language: "Audio language",
    video_light: "Video light",
    picture: "Picture",
    picture_fit: "Fit",
    picture_fill: "Fill screen",
    picture_stretch: "Stretch",
    subtitles: "Subtitles",
    sub_converting: "Converting image subtitles to text…",
    sub_failed: "Conversion failed. Add an SRT file.",
    sub_style: "Subtitle style",
    sub_size: "Size",
    sub_height: "Height",
    sub_text: "Text",
    sub_text_opacity: "Text opacity",
    sub_back: "Background",
    sub_back_opacity: "Background opacity",
    shuffle: "Shuffle",
    repeat: "Repeat",
    play_next: "Play next",
    off: "Off",
    on: "On",
    one: "One",
    all: "All",
    add_file: "Add a file",
    now_playing: "Now playing",
    my_playlist: "My playlist",
    add: "Add",
    select_files: "Select files",
    add_folder: "Add folder",
    new_playlist: "New playlist",
    auto: "Auto",
    edit: "Edit",
    done: "Done",
    nothing_here_yet: "Nothing here yet",
    or_drop_them_here: "Or drop them here",
    on_top_while_playing: "On top while playing",
    always_on_top: "Always on top",
    never_on_top: "Never on top",
    cannot_play: "This file cannot be played",
    file_missing: "This file is no longer there",
    continue_from: "Continue from {}?",
    ok: "OK",
    start_again: "Start again",

    play: "Play",
    pause: "Pause",
    next: "Next",
    volume: "Volume",
    mute: "Mute",
    playlist: "Playlist",
    popup: "Pop-up",
    more: "More",
    fullscreen: "Full screen",
    exit_fullscreen: "Exit full screen",
    window: "Window",
    close: "Close",
    back: "Back",
    move_up: "Move up",
    remove: "Remove",
    default_playlist_prefix: "Playlist",
    unknown_track: "Track",
};

const AMHARIC: Strings = Strings {
    speed: "ፍጥነት",
    audio_language: "የድምፅ ቋንቋ",
    video_light: "የቪዲዮ ብርሃን",
    picture: "የምስል ቅርጽ",
    picture_fit: "ሙሉው ይታይ",
    picture_fill: "ማያውን ሙላ",
    picture_stretch: "ወጥር",
    subtitles: "የግርጌ ጽሑፍ",
    sub_converting: "የምስል ትርጉም ወደ ጽሑፍ እየተቀየረ ነው…",
    sub_failed: "መቀየር አልተቻለም። የ SRT ፋይል ያክሉ።",
    sub_style: "ገጽታ",
    sub_size: "መጠን",
    sub_height: "ከፍታ",
    sub_text: "ጽሑፍ",
    sub_text_opacity: "የጽሑፍ ድምቀት",
    sub_back: "ዳራ",
    sub_back_opacity: "የዳራ ድምቀት",
    shuffle: "አደባልቅ",
    repeat: "ድገም",
    play_next: "ቀጣዩን አጫውት",
    off: "ጠፍቷል",
    on: "በርቷል",
    one: "አንዱን",
    all: "ሁሉንም",
    add_file: "ፋይል ጨምር",
    now_playing: "አሁን የሚጫወት",
    my_playlist: "የእኔ ዝርዝር",
    add: "ጨምር",
    select_files: "ፋይሎች ምረጥ",
    add_folder: "አቃፊ ጨምር",
    new_playlist: "አዲስ ዝርዝር",
    auto: "በራሱ",
    edit: "አስተካክል",
    done: "ጨርስ",
    nothing_here_yet: "እስካሁን ምንም የለም",
    or_drop_them_here: "ወይም ወደዚህ ጎትት",
    on_top_while_playing: "ሲጫወት ከላይ",
    always_on_top: "ሁልጊዜ ከላይ",
    never_on_top: "ከላይ አይሁን",
    cannot_play: "ይህን ፋይል ማጫወት አልተቻለም",
    file_missing: "ፋይሉ ከቦታው የለም",
    continue_from: "ከ {} ይቀጥል?",
    ok: "እሺ",
    start_again: "ከመጀመሪያው",

    play: "አጫውት",
    pause: "አቁም",
    next: "ቀጣይ",
    volume: "ድምፅ",
    mute: "ድምፅ ዝጋ",
    playlist: "ዝርዝር",
    popup: "ብቅ ባይ",
    more: "ተጨማሪ",
    fullscreen: "ሙሉ ማያ",
    exit_fullscreen: "ከሙሉ ማያ ውጣ",
    window: "መስኮት",
    close: "ዝጋ",
    back: "ተመለስ",
    move_up: "ወደ ላይ ውሰድ",
    remove: "አስወግድ",
    default_playlist_prefix: "ዝርዝር",
    unknown_track: "ትራክ",
};

pub fn strings(lang: Language) -> &'static Strings {
    match lang {
        Language::English => &ENGLISH,
        Language::Amharic => &AMHARIC,
    }
}

fn language_from_lang_id(lang_id: u16) -> Language {
    let primary = lang_id & 0x03FF;
    if primary == LANG_AMHARIC {
        Language::Amharic
    } else {
        Language::English
    }
}

pub fn detect_windows_language() -> Language {
    let lang_id = unsafe { GetUserDefaultUILanguage() };
    language_from_lang_id(lang_id)
}

pub fn font_family(lang: Language) -> &'static str {
    match lang {
        Language::Amharic => "Ebrima",
        Language::English => "Segoe UI Variable Text",
    }
}

pub fn popup_mode_label(s: &Strings, mode: PopupOnTop) -> &'static str {
    match mode {
        PopupOnTop::WhilePlaying => s.on_top_while_playing,
        PopupOnTop::Always => s.always_on_top,
        PopupOnTop::Never => s.never_on_top,
    }
}

pub fn repeat_label(s: &Strings, mode: RepeatMode) -> &'static str {
    match mode {
        RepeatMode::Off => s.off,
        RepeatMode::One => s.one,
        RepeatMode::All => s.all,
    }
}

/// Label for `contracts::PICTURE_MODES[idx]`.
pub fn picture_label(s: &Strings, idx: usize) -> &'static str {
    [
        s.picture_fit,
        s.picture_fill,
        s.picture_stretch,
        "16:9",
        "4:3",
        "21:9",
    ][idx]
}

pub fn on_off_label(s: &Strings, on: bool) -> &'static str {
    if on { s.on } else { s.off }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all_fields(s: &Strings) -> Vec<&'static str> {
        vec![
            s.speed,
            s.audio_language,
            s.video_light,
            s.picture,
            s.picture_fit,
            s.picture_fill,
            s.picture_stretch,
            s.subtitles,
            s.sub_converting,
            s.sub_failed,
            s.sub_style,
            s.sub_size,
            s.sub_height,
            s.sub_text,
            s.sub_text_opacity,
            s.sub_back,
            s.sub_back_opacity,
            s.shuffle,
            s.repeat,
            s.play_next,
            s.off,
            s.on,
            s.one,
            s.all,
            s.add_file,
            s.now_playing,
            s.my_playlist,
            s.add,
            s.select_files,
            s.add_folder,
            s.new_playlist,
            s.auto,
            s.edit,
            s.done,
            s.nothing_here_yet,
            s.or_drop_them_here,
            s.on_top_while_playing,
            s.always_on_top,
            s.never_on_top,
            s.cannot_play,
            s.file_missing,
            s.continue_from,
            s.ok,
            s.start_again,
            s.play,
            s.pause,
            s.next,
            s.volume,
            s.mute,
            s.playlist,
            s.popup,
            s.more,
            s.fullscreen,
            s.exit_fullscreen,
            s.window,
            s.close,
            s.back,
            s.move_up,
            s.remove,
            s.default_playlist_prefix,
            s.unknown_track,
        ]
    }

    #[test]
    fn no_empty_strings() {
        for lang in [Language::English, Language::Amharic] {
            for field in all_fields(strings(lang)) {
                assert!(!field.trim().is_empty(), "empty string in {lang:?}");
            }
        }
    }

    #[test]
    fn matches_design_section_13() {
        let en = strings(Language::English);
        let am = strings(Language::Amharic);
        let pairs = [
            (en.speed, am.speed, "Speed", "ፍጥነት"),
            (
                en.audio_language,
                am.audio_language,
                "Audio language",
                "የድምፅ ቋንቋ",
            ),
            (en.video_light, am.video_light, "Video light", "የቪዲዮ ብርሃን"),
            (en.subtitles, am.subtitles, "Subtitles", "የግርጌ ጽሑፍ"),
            (en.shuffle, am.shuffle, "Shuffle", "አደባልቅ"),
            (en.repeat, am.repeat, "Repeat", "ድገም"),
            (en.play_next, am.play_next, "Play next", "ቀጣዩን አጫውት"),
            (en.off, am.off, "Off", "ጠፍቷል"),
            (en.on, am.on, "On", "በርቷል"),
            (en.one, am.one, "One", "አንዱን"),
            (en.all, am.all, "All", "ሁሉንም"),
            (en.add_file, am.add_file, "Add a file", "ፋይል ጨምር"),
            (en.now_playing, am.now_playing, "Now playing", "አሁን የሚጫወት"),
            (en.my_playlist, am.my_playlist, "My playlist", "የእኔ ዝርዝር"),
            (en.add, am.add, "Add", "ጨምር"),
            (en.select_files, am.select_files, "Select files", "ፋይሎች ምረጥ"),
            (en.add_folder, am.add_folder, "Add folder", "አቃፊ ጨምር"),
            (en.new_playlist, am.new_playlist, "New playlist", "አዲስ ዝርዝር"),
            (en.auto, am.auto, "Auto", "በራሱ"),
            (en.edit, am.edit, "Edit", "አስተካክል"),
            (en.done, am.done, "Done", "ጨርስ"),
            (
                en.nothing_here_yet,
                am.nothing_here_yet,
                "Nothing here yet",
                "እስካሁን ምንም የለም",
            ),
            (
                en.or_drop_them_here,
                am.or_drop_them_here,
                "Or drop them here",
                "ወይም ወደዚህ ጎትት",
            ),
            (
                en.on_top_while_playing,
                am.on_top_while_playing,
                "On top while playing",
                "ሲጫወት ከላይ",
            ),
            (
                en.always_on_top,
                am.always_on_top,
                "Always on top",
                "ሁልጊዜ ከላይ",
            ),
            (en.never_on_top, am.never_on_top, "Never on top", "ከላይ አይሁን"),
            (
                en.cannot_play,
                am.cannot_play,
                "This file cannot be played",
                "ይህን ፋይል ማጫወት አልተቻለም",
            ),
            (
                en.file_missing,
                am.file_missing,
                "This file is no longer there",
                "ፋይሉ ከቦታው የለም",
            ),
        ];
        for (got_en, got_am, want_en, want_am) in pairs {
            assert_eq!(got_en, want_en);
            assert_eq!(got_am, want_am);
        }
        assert!(en.continue_from.contains("{}") && am.continue_from.contains("{}"));
        assert_eq!(en.default_playlist_prefix, "Playlist");
        assert_eq!(am.default_playlist_prefix, "ዝርዝር");
        assert_eq!(en.unknown_track, "Track");
        assert_eq!(am.unknown_track, "ትራክ");
    }

    #[test]
    fn helpers_work() {
        let en = strings(Language::English);
        let am = strings(Language::Amharic);

        assert_eq!(font_family(Language::English), "Segoe UI Variable Text");
        assert_eq!(font_family(Language::Amharic), "Ebrima");

        assert_eq!(
            popup_mode_label(en, PopupOnTop::WhilePlaying),
            "On top while playing"
        );
        assert_eq!(popup_mode_label(en, PopupOnTop::Always), "Always on top");
        assert_eq!(popup_mode_label(en, PopupOnTop::Never), "Never on top");
        assert_eq!(popup_mode_label(am, PopupOnTop::WhilePlaying), "ሲጫወት ከላይ");
        assert_eq!(popup_mode_label(am, PopupOnTop::Always), "ሁልጊዜ ከላይ");
        assert_eq!(popup_mode_label(am, PopupOnTop::Never), "ከላይ አይሁን");

        assert_eq!(repeat_label(en, RepeatMode::Off), "Off");
        assert_eq!(repeat_label(en, RepeatMode::One), "One");
        assert_eq!(repeat_label(en, RepeatMode::All), "All");
        assert_eq!(repeat_label(am, RepeatMode::Off), "ጠፍቷል");
        assert_eq!(repeat_label(am, RepeatMode::One), "አንዱን");
        assert_eq!(repeat_label(am, RepeatMode::All), "ሁሉንም");

        assert_eq!(on_off_label(en, true), "On");
        assert_eq!(on_off_label(en, false), "Off");
        assert_eq!(on_off_label(am, true), "በርቷል");
        assert_eq!(on_off_label(am, false), "ጠፍቷል");

        assert_eq!(language_from_lang_id(0x045E), Language::Amharic);
        assert_eq!(language_from_lang_id(0x005E), Language::Amharic);
        assert_eq!(language_from_lang_id(0x0409), Language::English);
        assert_eq!(language_from_lang_id(0x0412), Language::English);

        // Smoke test Windows call does not panic.
        let _ = detect_windows_language();
    }
}
