use std::path::PathBuf;
use text::Strings;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
    CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
use windows::Win32::UI::Shell::{
    FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog,
    IFileOpenDialog, SIGDN_FILESYSPATH,
};
use windows::core::{PCWSTR, w};

struct ComGuard(bool);
impl ComGuard {
    fn new() -> Self {
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self(hr.is_ok())
    }
}
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.0 {
            unsafe { CoUninitialize() };
        }
    }
}

fn wide_z(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn pick_media_files(owner: HWND, s: &Strings) -> Vec<PathBuf> {
    let _com = ComGuard::new();
    let Ok(dialog): windows::core::Result<IFileOpenDialog> =
        (unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) })
    else {
        return Vec::new();
    };
    let filters = [
        COMDLG_FILTERSPEC {
            pszName: w!("Media"),
            pszSpec: w!(
                "*.mp4;*.mkv;*.avi;*.mov;*.wmv;*.flv;*.webm;*.m4v;*.mpg;*.mpeg;*.ts;*.m2ts;*.3gp;*.ogv;*.mp3;*.flac;*.wav;*.m4a;*.aac;*.ogg;*.opus;*.wma;*.alac;*.aiff;*.ape"
            ),
        },
        COMDLG_FILTERSPEC {
            pszName: w!("*.*"),
            pszSpec: w!("*.*"),
        },
    ];
    let title = wide_z(s.select_files);
    let mut paths = Vec::new();
    unsafe {
        if let Ok(opts) = dialog.GetOptions() {
            let _ = dialog
                .SetOptions(opts | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        }
        let _ = dialog.SetFileTypes(&filters);
        let _ = dialog.SetTitle(PCWSTR(title.as_ptr()));
        if dialog.Show(Some(owner)).is_ok()
            && let Ok(results) = dialog.GetResults()
            && let Ok(count) = results.GetCount()
        {
            for i in 0..count {
                if let Ok(item) = results.GetItemAt(i)
                    && let Ok(pwstr) = item.GetDisplayName(SIGDN_FILESYSPATH)
                {
                    if let Ok(st) = pwstr.to_string() {
                        paths.push(PathBuf::from(st));
                    }
                    CoTaskMemFree(Some(pwstr.0.cast()));
                }
            }
        }
    }
    paths
}

pub fn pick_folder(owner: HWND, s: &Strings) -> Option<PathBuf> {
    let _com = ComGuard::new();
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let title = wide_z(s.add_folder);
    unsafe {
        if let Ok(opts) = dialog.GetOptions() {
            let _ = dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
        }
        let _ = dialog.SetTitle(PCWSTR(title.as_ptr()));
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let st = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0.cast()));
        st.map(PathBuf::from)
    }
}

pub fn pick_subtitle_file(owner: HWND, s: &Strings) -> Option<PathBuf> {
    let _com = ComGuard::new();
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let sub_label = wide_z(s.subtitles);
    let filters = [
        COMDLG_FILTERSPEC {
            pszName: PCWSTR(sub_label.as_ptr()),
            pszSpec: w!("*.srt;*.ass;*.ssa;*.vtt;*.sub;*.idx"),
        },
        COMDLG_FILTERSPEC {
            pszName: w!("*.*"),
            pszSpec: w!("*.*"),
        },
    ];
    let title = wide_z(s.add_file);
    unsafe {
        if let Ok(opts) = dialog.GetOptions() {
            let _ = dialog.SetOptions(opts | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        }
        let _ = dialog.SetFileTypes(&filters);
        let _ = dialog.SetTitle(PCWSTR(title.as_ptr()));
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let st = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0.cast()));
        st.map(PathBuf::from)
    }
}
