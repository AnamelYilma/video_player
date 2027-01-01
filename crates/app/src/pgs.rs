use std::io::{self, Read, Write};
use windows::{
    Globalization::Language,
    Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap},
    Media::Ocr::OcrEngine,
    Storage::Streams::DataWriter,
    core::HSTRING,
};

fn decode(data: &[u8], palette: &[u8; 256]) -> Option<(Vec<u8>, usize, usize)> {
    if data.len() < 11 || data[3] != 0xc0 {
        return None;
    }
    let w = u16::from_be_bytes([data[7], data[8]]) as usize;
    let h = u16::from_be_bytes([data[9], data[10]]) as usize;
    if w == 0 || h == 0 || w > 4000 || h > 1200 {
        return None;
    }
    let stride = w + 24;
    let mut pixels = vec![255; stride * (h + 24)];
    let mut codes = data[11..].iter().copied();
    for y in 12..h + 12 {
        let mut x = 0;
        loop {
            let index = codes.next()?;
            let (count, color) = if index != 0 {
                (1, index)
            } else {
                let flags = codes.next()?;
                if flags == 0 {
                    break;
                }
                let mut n = (flags & 63) as usize;
                if flags & 64 != 0 {
                    n = n * 256 + codes.next()? as usize
                }
                (n, if flags & 128 != 0 { codes.next()? } else { 0 })
            };
            if x + count > w {
                return None;
            }
            let start = y * stride + 12 + x;
            pixels[start..start + count].fill(palette[color as usize]);
            x += count;
        }
    }
    Some((pixels, stride, h + 24))
}

fn stamp(ms: u64) -> String {
    format!(
        "{:02}:{:02}:{:02},{:03}",
        ms / 3600000,
        ms / 60000 % 60,
        ms / 1000 % 60,
        ms % 1000
    )
}

pub fn convert(mut input: impl Read, mut out: impl Write, lang: &str) -> io::Result<usize> {
    let engine =
        OcrEngine::TryCreateFromLanguage(&Language::CreateLanguage(&HSTRING::from(lang))?)?;
    let mut palette = [255; 256];
    let mut pending = None;
    let mut count = 0;
    let mut header = [0; 13];
    while input.read(&mut header[..1])? != 0 {
        input.read_exact(&mut header[1..])?;
        if &header[..2] != b"PG" {
            return Err(io::ErrorKind::InvalidData.into());
        }
        let ms = u32::from_be_bytes(header[2..6].try_into().unwrap()) as u64 / 90;
        let mut data = vec![0; u16::from_be_bytes([header[11], header[12]]) as usize];
        input.read_exact(&mut data)?;
        match header[10] {
            0x16 => {
                if let Some((start, text)) = pending.take() {
                    if ms > start {
                        count += 1;
                        writeln!(out, "{count}\n{} --> {}\n{text}\n", stamp(start), stamp(ms))?;
                    }
                }
            }
            0x14 if data.len() >= 2 => {
                palette.fill(255);
                for p in data[2..].chunks_exact(5) {
                    palette[p[0] as usize] = 255 - (p[1] as u16 * p[4] as u16 / 255) as u8;
                }
            }
            0x15 => {
                let (pixels, w, h) = decode(&data, &palette).ok_or(io::ErrorKind::InvalidData)?;
                for scale in [1, 2, 3] {
                    let writer = DataWriter::new()?;
                    let (width, height) = (w / scale, h / scale);
                    if scale == 1 {
                        writer.WriteBytes(&pixels)?;
                    } else {
                        let smaller: Vec<_> = (0..width * height)
                            .map(|i| pixels[(i / width * w + i % width) * scale])
                            .collect();
                        writer.WriteBytes(&smaller)?;
                    }
                    let bitmap = SoftwareBitmap::CreateCopyFromBuffer(
                        &writer.DetachBuffer()?,
                        BitmapPixelFormat::Gray8,
                        width as i32,
                        height as i32,
                    )?;
                    let result = engine.RecognizeAsync(&bitmap)?.join()?;
                    let mut lines = Vec::new();
                    for line in result.Lines()? {
                        lines.push(line.Text()?.to_string_lossy());
                    }
                    if !lines.is_empty() {
                        pending = Some((ms, lines.join("\n")));
                        break;
                    }
                }
            }
            _ => {}
        }
    }
    Ok(count)
}

use std::{
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

pub fn cache_path(media: &Path, stream: i64) -> Option<PathBuf> {
    let info = media.metadata().ok()?;
    let modified = info
        .modified()
        .ok()?
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_nanos();
    Some(library::data_dir().join("subtitles").join(format!(
        "{}-{}-{modified}-{stream}.eng.srt",
        util::path_hash_hex(media),
        info.len()
    )))
}

pub fn extract(media: &Path, stream: i64, output: &Path) -> io::Result<()> {
    use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
    unsafe {
        RoInitialize(RO_INIT_MULTITHREADED)?;
    }
    let ffmpeg = std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join("ffmpeg.exe"))
        .find(|p| p.is_file())
        .ok_or(io::ErrorKind::NotFound)?;
    let mut child = Command::new(ffmpeg)
        .creation_flags(0x08000000)
        .args([
            "-nostdin",
            "-v",
            "error",
            "-protocol_whitelist",
            "file",
            "-f",
            "matroska",
            "-i",
        ])
        .arg(media)
        .args([
            "-map",
            &format!("0:{stream}"),
            "-c",
            "copy",
            "-f",
            "sup",
            "pipe:1",
        ])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let mut srt = Vec::new();
    let result = convert(
        io::BufReader::new(child.stdout.take().unwrap()),
        &mut srt,
        "en-US",
    );
    if result.is_err() {
        let _ = child.kill();
    }
    let status = child.wait()?;
    if !status.success() || result? == 0 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    library::atomic_write(output, &srt)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pgs_rle_is_bounded() {
        let mut object = [0, 0, 0, 192, 0, 0, 0, 0, 3, 0, 1, 0, 131, 1, 0, 0];
        let mut palette = [255; 256];
        palette[1] = 0;
        let (image, stride, _) = decode(&object, &palette).unwrap();
        assert_eq!(&image[12 * stride + 12..12 * stride + 15], &[0, 0, 0]);
        object[12] = 132;
        assert!(decode(&object, &palette).is_none());
        assert!(decode(&object[..10], &palette).is_none());
        assert_eq!(stamp(38580), "00:00:38,580");
    }
}
