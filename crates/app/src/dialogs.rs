use std::path::PathBuf;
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

struct ComGuard;
impl ComGuard {
    fn new() -> Self {
        let _ = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        Self
    }
}
impl Drop for ComGuard {
    fn drop(&mut self) {
        unsafe { CoUninitialize() };
    }
}

pub fn pick_media_files(owner: HWND) -> Vec<PathBuf> {
    let _com = ComGuard::new();
    let Ok(dialog): windows::core::Result<IFileOpenDialog> =
        (unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) })
    else {
        return Vec::new();
    };
    let filters = [
        COMDLG_FILTERSPEC {
            pszName: w!("Media files"),
            pszSpec: w!(
                "*.mp4;*.mkv;*.avi;*.mov;*.wmv;*.flv;*.webm;*.m4v;*.mpg;*.mpeg;*.ts;*.m2ts;*.3gp;*.ogv;*.mp3;*.flac;*.wav;*.m4a;*.aac;*.ogg;*.opus;*.wma;*.alac;*.aiff;*.ape"
            ),
        },
        COMDLG_FILTERSPEC {
            pszName: w!("All files"),
            pszSpec: w!("*.*"),
        },
    ];
    let mut paths = Vec::new();
    unsafe {
        if let Ok(opts) = dialog.GetOptions() {
            let _ = dialog.SetOptions(
                opts | FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM,
            );
        }
        let _ = dialog.SetFileTypes(&filters);
        let _ = dialog.SetTitle(w!("Select files"));
        if dialog.Show(Some(owner)).is_ok()
            && let Ok(results) = dialog.GetResults()
            && let Ok(count) = results.GetCount()
        {
            for i in 0..count {
                if let Ok(item) = results.GetItemAt(i)
                    && let Ok(pwstr) = item.GetDisplayName(SIGDN_FILESYSPATH)
                {
                    if let Ok(s) = pwstr.to_string() {
                        paths.push(PathBuf::from(s));
                    }
                    CoTaskMemFree(Some(pwstr.0.cast()));
                }
            }
        }
    }
    paths
}

pub fn pick_folder(owner: HWND) -> Option<PathBuf> {
    let _com = ComGuard::new();
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
    unsafe {
        if let Ok(opts) = dialog.GetOptions() {
            let _ = dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM);
        }
        let _ = dialog.SetTitle(w!("Add folder"));
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0.cast()));
        s.map(PathBuf::from)
    }
}

pub fn pick_subtitle_file(owner: HWND) -> Option<PathBuf> {
    let _com = ComGuard::new();
    let dialog: IFileOpenDialog =
        unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.ok()?;
    let filters = [
        COMDLG_FILTERSPEC {
            pszName: w!("Subtitles"),
            pszSpec: w!("*.srt;*.ass;*.ssa;*.vtt;*.sub"),
        },
        COMDLG_FILTERSPEC {
            pszName: w!("All files"),
            pszSpec: w!("*.*"),
        },
    ];
    unsafe {
        if let Ok(opts) = dialog.GetOptions() {
            let _ = dialog.SetOptions(opts | FOS_FILEMUSTEXIST | FOS_FORCEFILESYSTEM);
        }
        let _ = dialog.SetFileTypes(&filters);
        let _ = dialog.SetTitle(PCWSTR(w!("Add a file").as_ptr()));
        dialog.Show(Some(owner)).ok()?;
        let item = dialog.GetResult().ok()?;
        let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let s = pwstr.to_string().ok();
        CoTaskMemFree(Some(pwstr.0.cast()));
        s.map(PathBuf::from)
    }
}
