use contracts::{AppError, TrackInfo};
use std::ffi::{CStr, CString, c_char, c_double, c_int, c_void};
use std::path::{Path, PathBuf};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use windows::Win32::Foundation::{FreeLibrary, HMODULE, HWND, LPARAM, WPARAM};
use windows::Win32::Media::Audio::{
    AUDCLNT_SHAREMODE_SHARED, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
    eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
};
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::Win32::UI::WindowsAndMessaging::PostMessageW;
use windows::core::{PCSTR, PCWSTR};

pub const WM_MPV_WAKEUP: u32 = 0x8000 + 42; // WM_APP + 42

const MPV_FORMAT_NONE: c_int = 0;
const MPV_FORMAT_STRING: c_int = 1;
const MPV_FORMAT_FLAG: c_int = 3;
const MPV_FORMAT_INT64: c_int = 4;
const MPV_FORMAT_DOUBLE: c_int = 5;

const MPV_EVENT_NONE: c_int = 0;
const MPV_EVENT_SHUTDOWN: c_int = 1;
const MPV_EVENT_START_FILE: c_int = 6;
const MPV_EVENT_END_FILE: c_int = 7;
const MPV_EVENT_FILE_LOADED: c_int = 8;
const MPV_EVENT_VIDEO_RECONFIG: c_int = 17;
const MPV_EVENT_PLAYBACK_RESTART: c_int = 21;
const MPV_EVENT_PROPERTY_CHANGE: c_int = 22;

const MPV_END_FILE_REASON_EOF: c_int = 0;
const MPV_END_FILE_REASON_ERROR: c_int = 4;

#[repr(C)]
struct MpvEvent {
    event_id: c_int,
    error: c_int,
    reply_userdata: u64,
    data: *mut c_void,
}

#[repr(C)]
struct MpvEventProperty {
    name: *const c_char,
    format: c_int,
    data: *mut c_void,
}

#[repr(C)]
struct MpvEventEndFile {
    reason: c_int,
    error: c_int,
    playlist_entry_id: i64,
}

type MpvHandle = c_void;
type WakeupCb = Option<unsafe extern "C" fn(ctx: *mut c_void)>;

type MpvCreateFn = unsafe extern "C" fn() -> *mut MpvHandle;
type MpvInitializeFn = unsafe extern "C" fn(*mut MpvHandle) -> c_int;
type MpvTerminateDestroyFn = unsafe extern "C" fn(*mut MpvHandle);
type MpvSetOptionStringFn =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type MpvSetOptionFn =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type MpvCommandFn = unsafe extern "C" fn(*mut MpvHandle, *const *const c_char) -> c_int;
type MpvSetPropertyStringFn =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, *const c_char) -> c_int;
type MpvSetPropertyFn =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type MpvGetPropertyStringFn = unsafe extern "C" fn(*mut MpvHandle, *const c_char) -> *mut c_char;
type MpvGetPropertyFn =
    unsafe extern "C" fn(*mut MpvHandle, *const c_char, c_int, *mut c_void) -> c_int;
type MpvObservePropertyFn =
    unsafe extern "C" fn(*mut MpvHandle, u64, *const c_char, c_int) -> c_int;
type MpvWaitEventFn = unsafe extern "C" fn(*mut MpvHandle, c_double) -> *mut MpvEvent;
type MpvSetWakeupCallbackFn = unsafe extern "C" fn(*mut MpvHandle, WakeupCb, *mut c_void);
type MpvErrorStringFn = unsafe extern "C" fn(c_int) -> *const c_char;
type MpvFreeFn = unsafe extern "C" fn(*mut c_void);

#[derive(Clone, Copy)]
struct MpvApi {
    create: MpvCreateFn,
    initialize: MpvInitializeFn,
    terminate_destroy: MpvTerminateDestroyFn,
    set_option_string: MpvSetOptionStringFn,
    set_option: MpvSetOptionFn,
    command: MpvCommandFn,
    set_property_string: MpvSetPropertyStringFn,
    set_property: MpvSetPropertyFn,
    get_property_string: MpvGetPropertyStringFn,
    get_property: MpvGetPropertyFn,
    observe_property: MpvObservePropertyFn,
    wait_event: MpvWaitEventFn,
    set_wakeup_callback: MpvSetWakeupCallbackFn,
    error_string: MpvErrorStringFn,
    free: MpvFreeFn,
}

unsafe fn sym<T: Copy>(module: HMODULE, name: &CStr) -> Result<T, AppError> {
    #[cfg(not(target_arch = "x86_64"))]
    compile_error!("libmpv dynamic loader expects x86_64 Windows ABI");
    let proc = unsafe { GetProcAddress(module, PCSTR(name.as_ptr().cast())) }.ok_or_else(|| {
        AppError::new(format!("missing libmpv symbol: {}", name.to_string_lossy()))
    })?;
    // SAFETY: On x86_64 Windows, `extern "system"` and `extern "C"` share the same ABI.
    Ok(unsafe { std::mem::transmute_copy(&proc) })
}

impl MpvApi {
    unsafe fn load(module: HMODULE) -> Result<Self, AppError> {
        Ok(Self {
            create: unsafe { sym(module, c"mpv_create")? },
            initialize: unsafe { sym(module, c"mpv_initialize")? },
            terminate_destroy: unsafe { sym(module, c"mpv_terminate_destroy")? },
            set_option_string: unsafe { sym(module, c"mpv_set_option_string")? },
            set_option: unsafe { sym(module, c"mpv_set_option")? },
            command: unsafe { sym(module, c"mpv_command")? },
            set_property_string: unsafe { sym(module, c"mpv_set_property_string")? },
            set_property: unsafe { sym(module, c"mpv_set_property")? },
            get_property_string: unsafe { sym(module, c"mpv_get_property_string")? },
            get_property: unsafe { sym(module, c"mpv_get_property")? },
            observe_property: unsafe { sym(module, c"mpv_observe_property")? },
            wait_event: unsafe { sym(module, c"mpv_wait_event")? },
            set_wakeup_callback: unsafe { sym(module, c"mpv_set_wakeup_callback")? },
            error_string: unsafe { sym(module, c"mpv_error_string")? },
            free: unsafe { sym(module, c"mpv_free")? },
        })
    }
}

pub fn find_libmpv_path() -> Result<PathBuf, AppError> {
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        let beside = dir.join("libmpv-2.dll");
        if beside.is_file() {
            return Ok(beside);
        }
    }
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let dev = PathBuf::from(local)
            .join("player-dev")
            .join("mpv")
            .join("libmpv-2.dll");
        if dev.is_file() {
            return Ok(dev);
        }
    }
    Err(AppError::new("libmpv-2.dll not found"))
}

fn to_wide_null(s: &std::ffi::OsStr) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    s.encode_wide().chain(std::iter::once(0)).collect()
}

/// One wake-up message at a time, so a burst of mpv events cannot flood the window queue.
static WAKEUP_QUEUED: AtomicBool = AtomicBool::new(false);

unsafe extern "C" fn wakeup_proc(userdata: *mut c_void) {
    let hwnd = HWND(userdata);
    if !hwnd.0.is_null() && !WAKEUP_QUEUED.swap(true, Ordering::AcqRel) {
        let _ = unsafe { PostMessageW(Some(hwnd), WM_MPV_WAKEUP, WPARAM(0), LPARAM(0)) };
    }
}

#[derive(Debug, Clone)]
pub enum MpvEventKind {
    StartFile,
    FileLoaded,
    EndOfFile,
    LoadError,
    VideoReconfig,
    PlaybackRestart,
    TimePos(f64),
    Duration(f64),
    Paused(bool),
    EofReached(bool),
    VideoDims(i64, i64),
    TrackListChanged,
    AidChanged,
    SidChanged,
    Shutdown,
}

/// Loads the 100 MB library while the window is being built. `MpvPlayer::new` then finds it ready.
pub fn preload() {
    std::thread::spawn(|| {
        if let Ok(path) = find_libmpv_path() {
            let wide = to_wide_null(path.as_os_str());
            // Kept loaded until the app ends.
            let _ = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) };
        }
    });
}

/// Wakes the sound device while the rest starts. mpv shows no picture before the sound is open,
/// which took up to 0.3 s when the PC was slow.
pub fn preload_audio() {
    std::thread::spawn(|| {
        let _ = unsafe { hold_audio_device(std::time::Duration::from_secs(5)) };
    });
}

unsafe fn hold_audio_device(time: std::time::Duration) -> windows::core::Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let device = devices.GetDefaultAudioEndpoint(eRender, eConsole)?;
        let client: IAudioClient = device.Activate(CLSCTX_ALL, None)?;
        let format = client.GetMixFormat()?;
        let opened = client.Initialize(AUDCLNT_SHAREMODE_SHARED, 0, 0, 0, format, None);
        CoTaskMemFree(Some(format as *const c_void));
        opened?;
        // Never started, so it plays nothing. It only keeps the device awake until mpv has it.
        std::thread::sleep(time);
    }
    Ok(())
}

pub struct MpvPlayer {
    module: HMODULE,
    api: MpvApi,
    ctx: *mut MpvHandle,
    dll_path: PathBuf,
    initialized: bool,
    last_dwidth: i64,
    last_dheight: i64,
}

impl MpvPlayer {
    pub fn new(video_hwnd: HWND, notify_hwnd: HWND) -> Result<Self, AppError> {
        let dll_path = find_libmpv_path()?;
        let wide = to_wide_null(dll_path.as_os_str());
        let module = unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }
            .map_err(|e| AppError::new(format!("LoadLibraryW failed: {e}")))?;
        let api = match unsafe { MpvApi::load(module) } {
            Ok(a) => a,
            Err(e) => {
                let _ = unsafe { FreeLibrary(module) };
                return Err(e);
            }
        };
        let ctx = unsafe { (api.create)() };
        if ctx.is_null() {
            let _ = unsafe { FreeLibrary(module) };
            return Err(AppError::new("mpv_create returned null"));
        }

        let mut player = Self {
            module,
            api,
            ctx,
            dll_path,
            initialized: false,
            last_dwidth: 0,
            last_dheight: 0,
        };

        let mut wid_val: i64 = video_hwnd.0 as isize as i64;
        let _ = unsafe {
            (player.api.set_option)(
                player.ctx,
                c"wid".as_ptr(),
                MPV_FORMAT_INT64,
                (&mut wid_val as *mut i64).cast(),
            )
        };

        let opts = [
            ("vo", "gpu-next"),
            // Light filters: the default ones make the first picture about 0.3 s later.
            ("scale", "spline36"),
            ("cscale", "bilinear"),
            ("dscale", "mitchell"),
            ("dither", "ordered"),
            ("gpu-context", "d3d11"),
            ("d3d11-output-mode", "window"),
            ("hwdec", "auto-safe"),
            ("keep-open", "yes"),
            ("idle", "yes"),
            ("load-scripts", "no"), // Zero Lua script bloat/startup delay (PRF-1, PRF-4).
            // mpv's own scripts are not covered by load-scripts. The app uses none of them.
            ("load-stats-overlay", "no"),
            ("load-console", "no"),
            ("load-auto-profiles", "no"),
            ("load-select", "no"),
            ("load-positioning", "no"),
            ("load-commands", "no"),
            ("ytdl", "no"),
            ("input-media-keys", "no"), // PRD §6: owner rejected media keys.
            ("audio-pitch-correction", "yes"),
            ("volume-max", "200"), // PLY-4: up to 200%.
            ("osc", "no"),
            ("osd-level", "0"),
            ("input-default-bindings", "no"),
            ("input-vo-keyboard", "no"),
            ("input-cursor", "no"),
            ("cursor-autohide", "no"),
            ("sub-auto", "no"), // We run our own non-blocking one-shot sidecar scan (LNG-4).
            ("sub-ass-override", "no"),
            ("sub-scale-by-window", "no"), // Exact pixel sizing from DESIGN.md §4.
            ("sub-font", "Segoe UI Semibold"),
            ("sub-border-style", "background-box"),
            ("sub-shadow-offset", "5"), // Space between the text and the edge of its box.
            ("sub-margin-y", "32"),
            ("sub-font-size", "28"),
            ("background-color", "#000000"),
            ("force-window", "yes"),
        ];
        for (k, v) in opts {
            let _ = player.set_option_str(k, v);
        }
        let shaders = library::shader_cache_dir();
        if std::fs::create_dir_all(&shaders).is_ok() {
            let _ = player.set_option_str("gpu-shader-cache-dir", &shaders.to_string_lossy());
        }

        let status = unsafe { (player.api.initialize)(player.ctx) };
        if status < 0 {
            let msg = player.err_string(status);
            return Err(AppError::new(format!("mpv_initialize failed: {msg}")));
        }
        player.initialized = true;

        unsafe {
            (player.api.set_wakeup_callback)(player.ctx, Some(wakeup_proc), notify_hwnd.0);
        }

        let observed = [
            (1, "time-pos", MPV_FORMAT_DOUBLE),
            (2, "duration", MPV_FORMAT_DOUBLE),
            (3, "pause", MPV_FORMAT_FLAG),
            (4, "eof-reached", MPV_FORMAT_FLAG),
            (5, "dwidth", MPV_FORMAT_INT64),
            (6, "dheight", MPV_FORMAT_INT64),
            (7, "track-list/count", MPV_FORMAT_INT64),
            (8, "aid", MPV_FORMAT_STRING),
            (9, "sid", MPV_FORMAT_STRING),
        ];
        for (id, name, fmt) in observed {
            if let Ok(cname) = CString::new(name) {
                unsafe { (player.api.observe_property)(player.ctx, id, cname.as_ptr(), fmt) };
            }
        }

        Ok(player)
    }

    pub fn dll_path(&self) -> &Path {
        &self.dll_path
    }

    fn err_string(&self, code: c_int) -> String {
        let p = unsafe { (self.api.error_string)(code) };
        if p.is_null() {
            format!("error {code}")
        } else {
            unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
        }
    }

    fn set_option_str(&self, name: &str, val: &str) -> Result<(), AppError> {
        let cn = CString::new(name).map_err(|e| AppError::new(e.to_string()))?;
        let cv = CString::new(val).map_err(|e| AppError::new(e.to_string()))?;
        let st = unsafe { (self.api.set_option_string)(self.ctx, cn.as_ptr(), cv.as_ptr()) };
        if st < 0 {
            Err(AppError::new(format!(
                "option {name}={val}: {}",
                self.err_string(st)
            )))
        } else {
            Ok(())
        }
    }

    pub fn set_prop_str(&self, name: &str, val: &str) {
        if let (Ok(cn), Ok(cv)) = (CString::new(name), CString::new(val)) {
            unsafe { (self.api.set_property_string)(self.ctx, cn.as_ptr(), cv.as_ptr()) };
        }
    }

    pub fn set_prop_f64(&self, name: &str, mut val: f64) {
        if let Ok(cn) = CString::new(name) {
            unsafe {
                (self.api.set_property)(
                    self.ctx,
                    cn.as_ptr(),
                    MPV_FORMAT_DOUBLE,
                    (&mut val as *mut f64).cast(),
                );
            }
        }
    }

    pub fn set_prop_i64(&self, name: &str, mut val: i64) {
        if let Ok(cn) = CString::new(name) {
            unsafe {
                (self.api.set_property)(
                    self.ctx,
                    cn.as_ptr(),
                    MPV_FORMAT_INT64,
                    (&mut val as *mut i64).cast(),
                );
            }
        }
    }

    pub fn set_prop_flag(&self, name: &str, val: bool) {
        let mut f: c_int = if val { 1 } else { 0 };
        if let Ok(cn) = CString::new(name) {
            unsafe {
                (self.api.set_property)(
                    self.ctx,
                    cn.as_ptr(),
                    MPV_FORMAT_FLAG,
                    (&mut f as *mut c_int).cast(),
                );
            }
        }
    }

    pub fn get_prop_str(&self, name: &str) -> Option<String> {
        let cn = CString::new(name).ok()?;
        let p = unsafe { (self.api.get_property_string)(self.ctx, cn.as_ptr()) };
        if p.is_null() {
            return None;
        }
        let s = unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned();
        unsafe { (self.api.free)(p.cast()) };
        Some(s)
    }

    pub fn get_prop_i64(&self, name: &str) -> Option<i64> {
        let cn = CString::new(name).ok()?;
        let mut val: i64 = 0;
        let st = unsafe {
            (self.api.get_property)(
                self.ctx,
                cn.as_ptr(),
                MPV_FORMAT_INT64,
                (&mut val as *mut i64).cast(),
            )
        };
        if st >= 0 { Some(val) } else { None }
    }

    pub fn command(&self, args: &[&str]) -> bool {
        let cargs: Vec<CString> = match args.iter().map(|s| CString::new(*s)).collect() {
            Ok(v) => v,
            Err(_) => return false,
        };
        let mut ptrs: Vec<*const c_char> = cargs.iter().map(|c| c.as_ptr()).collect();
        ptrs.push(ptr::null());
        unsafe { (self.api.command)(self.ctx, ptrs.as_ptr()) >= 0 }
    }

    pub fn load_file(&self, path: &Path, start_secs: f64) -> bool {
        let path_str = path.to_string_lossy();
        let ok = if start_secs > 1.0 {
            let opt = format!("start={start_secs:.3}");
            self.command(&["loadfile", &path_str, "replace", "-1", &opt])
        } else {
            self.command(&["loadfile", &path_str, "replace"])
        };
        self.set_prop_flag("pause", false);
        ok
    }

    pub fn stop(&self) {
        self.command(&["stop"]);
    }

    pub fn set_paused(&self, paused: bool) {
        self.set_prop_flag("pause", paused);
    }

    pub fn seek_abs(&self, secs: f64) {
        let s = format!("{secs:.3}");
        self.command(&["seek", &s, "absolute", "keyframes"]);
    }

    pub fn seek_abs_exact(&self, secs: f64) {
        let s = format!("{secs:.3}");
        self.command(&["seek", &s, "absolute", "exact"]);
    }

    pub fn seek_rel(&self, delta: f64) {
        let s = format!("{delta:.3}");
        self.command(&["seek", &s, "relative", "exact"]);
    }

    pub fn set_speed(&self, speed: f64) {
        self.set_prop_f64("speed", speed);
    }

    pub fn set_volume(&self, vol: i32) {
        self.set_prop_f64("volume", vol as f64);
    }

    pub fn set_muted(&self, muted: bool) {
        self.set_prop_flag("mute", muted);
    }

    /// Video light in percent; 100 is the film as it is. Works like a stronger or weaker lamp:
    /// black stays black, colors keep their tone, and bright parts do not burn out.
    pub fn set_video_light(&self, percent: i32) {
        if percent == 100 {
            self.set_prop_str("glsl-shaders", "");
            return;
        }
        let gain = (percent as f64 / 100.0).powf(2.2);
        let curve = if gain > 1.0 {
            format!("{gain:.4} / (1.0 + {:.4} * m)", gain - 1.0)
        } else {
            format!("{gain:.4}")
        };
        let code = format!(
            "//!HOOK OUTPUT\n//!BIND HOOKED\n//!DESC video light\nvec4 hook() {{\n\
             vec4 c = HOOKED_tex(HOOKED_pos);\n\
             vec3 l = pow(max(c.rgb, 0.0), vec3(2.2));\n\
             float m = min(max(l.r, max(l.g, l.b)), 1.0);\n\
             c.rgb = pow(l * ({curve}), vec3(1.0 / 2.2));\n\
             return c;\n}}\n"
        );
        let file = library::shader_cache_dir().join(format!("light-{percent}.glsl"));
        if std::fs::write(&file, code).is_ok() {
            self.set_prop_str("glsl-shaders", &file.to_string_lossy());
        }
    }

    pub fn set_picture(&self, (keep_shape, crop, aspect): (bool, f64, &str)) {
        self.set_prop_flag("keepaspect", keep_shape);
        self.set_prop_f64("panscan", crop);
        self.set_prop_str("video-aspect-override", aspect);
    }

    pub fn set_sub_margin_y(&self, margin_px: i64) {
        self.set_prop_i64("sub-margin-y", margin_px);
    }

    pub fn set_sub_font_size(&self, size_px: f64) {
        self.set_prop_f64("sub-font-size", size_px.max(14.0));
    }

    pub fn set_sub_style(&self, st: &contracts::Settings) {
        let argb = |color: i32, opacity: i32| {
            let alpha = (opacity * 255 + 50) / 100;
            format!("#{alpha:02X}{:06X}", contracts::SUB_COLORS[color as usize])
        };
        self.set_prop_str("sub-color", &argb(st.sub_color, st.sub_opacity));
        self.set_prop_str(
            "sub-back-color",
            &argb(st.sub_back_color, st.sub_back_opacity),
        );
        // Without a real box behind it, text needs an outline to be readable on a bright film.
        let outline = st.sub_opacity * (100 - st.sub_back_opacity) * 85 / 10000;
        self.set_prop_f64("sub-outline-size", 1.2);
        self.set_prop_str("sub-outline-color", &argb(6, outline));
        // 100 stops a little under the top edge.
        self.set_prop_i64("sub-pos", (100 - st.sub_position * 96 / 100) as i64);
        // Subtitles keep their own look until the user changes something. Then "strip" drops colors and
        // sizes written inside the file, which "force" leaves in place over the user's choice.
        let plain = contracts::Settings::default();
        let changed = (st.sub_size, st.sub_position, st.sub_color, st.sub_opacity)
            != (
                plain.sub_size,
                plain.sub_position,
                plain.sub_color,
                plain.sub_opacity,
            )
            || (st.sub_back_color, st.sub_back_opacity)
                != (plain.sub_back_color, plain.sub_back_opacity);
        self.set_prop_str("sub-ass-override", if changed { "strip" } else { "no" });
    }

    pub fn set_sub_visible(&self, visible: bool) {
        self.set_prop_flag("sub-visibility", visible);
    }

    pub fn set_audio_track(&self, id: i64) {
        self.set_prop_i64("aid", id);
    }

    pub fn set_sub_track(&self, id: Option<i64>) {
        match id {
            Some(id) => self.set_prop_i64("sid", id),
            None => self.set_prop_str("sid", "no"),
        }
    }

    pub fn add_sub_file(&self, path: &Path, select: bool) {
        let mode = if select { "select" } else { "auto" };
        let path_str = path.to_string_lossy();
        self.command(&["sub-add", &path_str, mode]);
    }

    pub fn get_tracks(&self) -> (Vec<TrackInfo>, Vec<TrackInfo>) {
        let mut audio = Vec::new();
        let mut subs = Vec::new();
        let count = self.get_prop_i64("track-list/count").unwrap_or(0);
        for i in 0..count {
            let kind = self
                .get_prop_str(&format!("track-list/{i}/type"))
                .unwrap_or_default();
            let id = self
                .get_prop_i64(&format!("track-list/{i}/id"))
                .unwrap_or(0);
            let title = self
                .get_prop_str(&format!("track-list/{i}/title"))
                .filter(|s| !s.is_empty());
            let lang = self
                .get_prop_str(&format!("track-list/{i}/lang"))
                .filter(|s| !s.is_empty());
            let selected = self
                .get_prop_str(&format!("track-list/{i}/selected"))
                .is_some_and(|s| s == "yes");
            let external = self
                .get_prop_str(&format!("track-list/{i}/external"))
                .is_some_and(|s| s == "yes");
            let info = TrackInfo {
                id,
                title,
                lang,
                selected,
                external,
            };
            match kind.as_str() {
                "audio" => audio.push(info),
                "sub" => subs.push(info),
                _ => {}
            }
        }
        (audio, subs)
    }

    pub fn poll_events(&mut self) -> Vec<MpvEventKind> {
        WAKEUP_QUEUED.store(false, Ordering::Release);
        let mut out = Vec::new();
        loop {
            let ev_ptr = unsafe { (self.api.wait_event)(self.ctx, 0.0) };
            if ev_ptr.is_null() {
                break;
            }
            let ev = unsafe { &*ev_ptr };
            match ev.event_id {
                MPV_EVENT_NONE => break,
                MPV_EVENT_SHUTDOWN => out.push(MpvEventKind::Shutdown),
                MPV_EVENT_START_FILE => out.push(MpvEventKind::StartFile),
                MPV_EVENT_FILE_LOADED => out.push(MpvEventKind::FileLoaded),
                MPV_EVENT_VIDEO_RECONFIG => out.push(MpvEventKind::VideoReconfig),
                MPV_EVENT_PLAYBACK_RESTART => out.push(MpvEventKind::PlaybackRestart),
                MPV_EVENT_END_FILE => {
                    if !ev.data.is_null() {
                        let ef = unsafe { &*(ev.data as *const MpvEventEndFile) };
                        if ef.reason == MPV_END_FILE_REASON_EOF {
                            out.push(MpvEventKind::EndOfFile);
                        } else if ef.reason == MPV_END_FILE_REASON_ERROR {
                            out.push(MpvEventKind::LoadError);
                        }
                    }
                }
                MPV_EVENT_PROPERTY_CHANGE => {
                    if ev.data.is_null() {
                        continue;
                    }
                    let prop = unsafe { &*(ev.data as *const MpvEventProperty) };
                    if prop.format == MPV_FORMAT_NONE || prop.data.is_null() {
                        continue;
                    }
                    match ev.reply_userdata {
                        1 if prop.format == MPV_FORMAT_DOUBLE => {
                            out.push(MpvEventKind::TimePos(unsafe {
                                *(prop.data as *const c_double)
                            }));
                        }
                        2 if prop.format == MPV_FORMAT_DOUBLE => {
                            out.push(MpvEventKind::Duration(unsafe {
                                *(prop.data as *const c_double)
                            }));
                        }
                        3 if prop.format == MPV_FORMAT_FLAG => {
                            out.push(MpvEventKind::Paused(
                                unsafe { *(prop.data as *const c_int) } != 0,
                            ));
                        }
                        4 if prop.format == MPV_FORMAT_FLAG => {
                            out.push(MpvEventKind::EofReached(
                                unsafe { *(prop.data as *const c_int) } != 0,
                            ));
                        }
                        5 if prop.format == MPV_FORMAT_INT64 => {
                            let w = unsafe { *(prop.data as *const i64) };
                            self.last_dwidth = w;
                            if w > 0 && self.last_dheight > 0 {
                                out.push(MpvEventKind::VideoDims(w, self.last_dheight));
                            }
                        }
                        6 if prop.format == MPV_FORMAT_INT64 => {
                            let h = unsafe { *(prop.data as *const i64) };
                            self.last_dheight = h;
                            if self.last_dwidth > 0 && h > 0 {
                                out.push(MpvEventKind::VideoDims(self.last_dwidth, h));
                            }
                        }
                        7 => out.push(MpvEventKind::TrackListChanged),
                        8 => out.push(MpvEventKind::AidChanged),
                        9 => out.push(MpvEventKind::SidChanged),
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        out
    }

    pub fn shutdown(&mut self) {
        if self.initialized {
            unsafe {
                (self.api.set_wakeup_callback)(self.ctx, None, ptr::null_mut());
            }
            self.command(&["quit"]);
            let deadline = std::time::Instant::now() + std::time::Duration::from_millis(800);
            while std::time::Instant::now() < deadline {
                let ev = unsafe { (self.api.wait_event)(self.ctx, 0.05) };
                if !ev.is_null() && unsafe { (*ev).event_id } == MPV_EVENT_SHUTDOWN {
                    break;
                }
            }
            self.initialized = false;
        }
    }
}

impl Drop for MpvPlayer {
    fn drop(&mut self) {
        unsafe {
            if self.initialized {
                (self.api.set_wakeup_callback)(self.ctx, None, ptr::null_mut());
            }
            (self.api.terminate_destroy)(self.ctx);
            let _ = FreeLibrary(self.module);
        }
    }
}

/// Generates a single 208x117 PNG thumbnail at 10% of the video using a short-lived headless libmpv.
/// Checks `cancel` during decoding and before renaming so shutdown is instant.
pub fn generate_thumbnail(
    dll_path: &Path,
    media_path: &Path,
    out_png: &Path,
    cancel: &AtomicBool,
) -> bool {
    if cancel.load(Ordering::Relaxed) || out_png.is_file() {
        return out_png.is_file();
    }
    let Some(parent) = out_png.parent() else {
        return false;
    };
    let _ = std::fs::create_dir_all(parent);
    let tmp_dir = parent.join(format!(
        "_tmp_{}_{}",
        std::process::id(),
        util::path_hash_hex(media_path)
    ));
    let _ = std::fs::remove_dir_all(&tmp_dir);
    if std::fs::create_dir_all(&tmp_dir).is_err() {
        return false;
    }

    let ok = (|| -> bool {
        let wide = to_wide_null(dll_path.as_os_str());
        let Ok(module) = (unsafe { LoadLibraryW(PCWSTR(wide.as_ptr())) }) else {
            return false;
        };
        let result = (|| -> bool {
            let Ok(api) = (unsafe { MpvApi::load(module) }) else {
                return false;
            };
            let ctx = unsafe { (api.create)() };
            if ctx.is_null() {
                return false;
            }
            let tmp_str = tmp_dir.to_string_lossy();
            let opts = [
                ("ao", "null"),
                ("sub", "no"),
                ("load-scripts", "no"),
                ("ytdl", "no"),
                ("osd-level", "0"),
                ("vo", "image"),
                ("vo-image-format", "png"),
                ("vo-image-outdir", &tmp_str),
                ("frames", "1"),
                ("start", "10%"),
                (
                    "vf",
                    "scale=208:117:force_original_aspect_ratio=increase,crop=208:117",
                ),
                ("hwdec", "no"),
            ];
            for (k, v) in opts {
                if let (Ok(ck), Ok(cv)) = (CString::new(k), CString::new(v)) {
                    unsafe { (api.set_option_string)(ctx, ck.as_ptr(), cv.as_ptr()) };
                }
            }
            if unsafe { (api.initialize)(ctx) } < 0 {
                unsafe { (api.terminate_destroy)(ctx) };
                return false;
            }
            let path_str = media_path.to_string_lossy();
            if let Ok(cp) = CString::new(path_str.as_ref()) {
                let args = [c"loadfile".as_ptr(), cp.as_ptr(), ptr::null()];
                unsafe { (api.command)(ctx, args.as_ptr()) };
            }
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(8);
            while std::time::Instant::now() < deadline {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let ev_ptr = unsafe { (api.wait_event)(ctx, 0.2) };
                if !ev_ptr.is_null() {
                    let id = unsafe { (*ev_ptr).event_id };
                    if id == MPV_EVENT_END_FILE || id == MPV_EVENT_SHUTDOWN {
                        break;
                    }
                }
            }
            unsafe { (api.terminate_destroy)(ctx) };
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            let produced = tmp_dir.join("00000001.png");
            if produced.is_file() {
                std::fs::rename(&produced, out_png).is_ok()
            } else {
                false
            }
        })();
        let _ = unsafe { FreeLibrary(module) };
        result
    })();

    let _ = std::fs::remove_dir_all(&tmp_dir);
    ok
}
