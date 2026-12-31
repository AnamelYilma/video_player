use contracts::Language;
use std::collections::HashMap;
use std::ffi::c_void;
use std::path::Path;
use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D_SIZE_U, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1CreateFactory, ID2D1Bitmap, ID2D1DCRenderTarget, ID2D1Factory, ID2D1HwndRenderTarget,
    ID2D1RenderTarget, D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1_HWND_RENDER_TARGET_PROPERTIES,
    D2D1_PRESENT_OPTIONS_NONE, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
    D2D1_RENDER_TARGET_USAGE_NONE,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_FEATURE, DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_MEASURING_MODE_NATURAL, DWRITE_PARAGRAPH_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING,
    DWRITE_TEXT_METRICS, DWRITE_TEXT_RANGE, DWRITE_TRIMMING, DWRITE_TRIMMING_GRANULARITY_CHARACTER,
    DWRITE_WORD_WRAPPING_NO_WRAP, DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
    IDWriteTextLayout,
};
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HDC,
    HGDIOBJ, ReleaseDC, SelectObject,
};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnLoad,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
};
use windows::Win32::UI::WindowsAndMessaging::{ULW_ALPHA, UpdateLayeredWindow};
use windows::core::{Interface, PCWSTR, Result, w};

pub fn hex_color(hex: u32, alpha: f32) -> D2D1_COLOR_F {
    let r = ((hex >> 16) & 0xFF) as f32 / 255.0;
    let g = ((hex >> 8) & 0xFF) as f32 / 255.0;
    let b = (hex & 0xFF) as f32 / 255.0;
    D2D1_COLOR_F { r, g, b, a: alpha }
}

pub fn rect_f(x: f32, y: f32, w: f32, h: f32) -> D2D_RECT_F {
    D2D_RECT_F {
        left: x,
        top: y,
        right: x + w,
        bottom: y + h,
    }
}

pub struct D2DContext {
    pub factory: ID2D1Factory,
    pub dwrite: IDWriteFactory,
    wic: Option<IWICImagingFactory>,
}

impl D2DContext {
    pub fn new() -> Result<Self> {
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            let factory: ID2D1Factory =
                D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let dwrite: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let wic: Option<IWICImagingFactory> =
                CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok();
            Ok(Self {
                factory,
                dwrite,
                wic,
            })
        }
    }

    pub fn create_text_format(
        &self,
        lang: Language,
        size_px: f32,
        semibold: bool,
        h_align: HAlign,
    ) -> Result<IDWriteTextFormat> {
        let family = match lang {
            Language::Amharic => w!("Ebrima"),
            Language::English => w!("Segoe UI Variable Text"),
        };
        let weight = if semibold {
            DWRITE_FONT_WEIGHT_SEMI_BOLD
        } else {
            DWRITE_FONT_WEIGHT_NORMAL
        };
        let fmt = unsafe {
            self.dwrite.CreateTextFormat(
                family,
                None,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                size_px,
                match lang {
                    Language::Amharic => w!("am-ET"),
                    Language::English => w!("en-US"),
                },
            )?
        };
        unsafe {
            let align = match h_align {
                HAlign::Left => DWRITE_TEXT_ALIGNMENT_LEADING,
                HAlign::Center => DWRITE_TEXT_ALIGNMENT_CENTER,
                HAlign::Right => DWRITE_TEXT_ALIGNMENT_TRAILING,
            };
            let _ = fmt.SetTextAlignment(align);
            let _ = fmt.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER);
            let _ = fmt.SetWordWrapping(DWRITE_WORD_WRAPPING_NO_WRAP);
            let trimming = DWRITE_TRIMMING {
                granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER,
                delimiter: 0,
                delimiterCount: 0,
            };
            if let Ok(ellipsis) = self.dwrite.CreateEllipsisTrimmingSign(&fmt) {
                let _ = fmt.SetTrimming(&trimming, &ellipsis);
            }
        }
        Ok(fmt)
    }

    pub fn create_layout(
        &self,
        text: &str,
        fmt: &IDWriteTextFormat,
        max_w: f32,
        max_h: f32,
        tabular_digits: bool,
    ) -> Result<IDWriteTextLayout> {
        let wide: Vec<u16> = text.encode_utf16().collect();
        let layout = unsafe {
            self.dwrite
                .CreateTextLayout(&wide, fmt, max_w.max(1.0), max_h.max(1.0))?
        };
        if tabular_digits && !wide.is_empty() {
            unsafe {
                if let Ok(typo) = self.dwrite.CreateTypography() {
                    let feat = DWRITE_FONT_FEATURE {
                        nameTag: DWRITE_FONT_FEATURE_TAG_TABULAR_FIGURES,
                        parameter: 1,
                    };
                    if typo.AddFontFeature(feat).is_ok() {
                        let range = DWRITE_TEXT_RANGE {
                            startPosition: 0,
                            length: wide.len() as u32,
                        };
                        let _ = layout.SetTypography(&typo, range);
                    }
                }
            }
        }
        Ok(layout)
    }

    pub fn measure_text_width(&self, text: &str, fmt: &IDWriteTextFormat, tabular: bool) -> f32 {
        let Ok(layout) = self.create_layout(text, fmt, 2000.0, 200.0, tabular) else {
            return 0.0;
        };
        let mut metrics = DWRITE_TEXT_METRICS::default();
        if unsafe { layout.GetMetrics(&mut metrics) }.is_ok() {
            metrics.widthIncludingTrailingWhitespace
        } else {
            0.0
        }
    }

    pub fn draw_text(
        &self,
        rt: &ID2D1RenderTarget,
        text: &str,
        fmt: &IDWriteTextFormat,
        rect: D2D_RECT_F,
        color: D2D1_COLOR_F,
        tabular: bool,
    ) {
        let w = (rect.right - rect.left).max(1.0);
        let h = (rect.bottom - rect.top).max(1.0);
        let Ok(layout) = self.create_layout(text, fmt, w, h, tabular) else {
            return;
        };
        let Ok(brush) = (unsafe { rt.CreateSolidColorBrush(&color, None) }) else {
            return;
        };
        let origin = windows::Foundation::Numerics::Vector2 {
            x: rect.left,
            y: rect.top,
        };
        unsafe {
            rt.DrawTextLayout(
                origin,
                &layout,
                &brush,
                windows::Win32::Graphics::Direct2D::D2D1_DRAW_TEXT_OPTIONS_CLIP,
            );
        }
        let _ = DWRITE_MEASURING_MODE_NATURAL;
    }

    pub fn load_bitmap_from_png(
        &self,
        rt: &ID2D1RenderTarget,
        path: &Path,
    ) -> Option<ID2D1Bitmap> {
        let wic = self.wic.as_ref()?;
        let wide: Vec<u16> = {
            use std::os::windows::ffi::OsStrExt;
            path.as_os_str()
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        };
        unsafe {
            let decoder = wic
                .CreateDecoderFromFilename(
                    PCWSTR(wide.as_ptr()),
                    None,
                    windows::Win32::Foundation::GENERIC_READ,
                    WICDecodeMetadataCacheOnLoad,
                )
                .ok()?;
            let frame = decoder.GetFrame(0).ok()?;
            let converter = wic.CreateFormatConverter().ok()?;
            converter
                .Initialize(
                    &frame,
                    &GUID_WICPixelFormat32bppPBGRA,
                    WICBitmapDitherTypeNone,
                    None,
                    0.0,
                    WICBitmapPaletteTypeCustom,
                )
                .ok()?;
            rt.CreateBitmapFromWicBitmap(&converter, None).ok()
        }
    }
}

#[derive(Clone, Copy)]
pub enum HAlign {
    Left,
    Center,
    Right,
}

/// Premultiplied 32-bit DIB surface backed by ID2D1DCRenderTarget, presented with UpdateLayeredWindow.
pub struct LayeredSurface {
    dc: HDC,
    bitmap: windows::Win32::Graphics::Gdi::HBITMAP,
    old_obj: HGDIOBJ,
    rt: ID2D1DCRenderTarget,
    pub width: i32,
    pub height: i32,
}

impl LayeredSurface {
    pub fn new(factory: &ID2D1Factory, width: i32, height: i32) -> Result<Self> {
        let w = width.max(1);
        let h = height.max(1);
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
            pixelFormat: D2D1_PIXEL_FORMAT {
                format: DXGI_FORMAT_B8G8R8A8_UNORM,
                alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
            },
            dpiX: 96.0,
            dpiY: 96.0,
            usage: D2D1_RENDER_TARGET_USAGE_NONE,
            minLevel: windows::Win32::Graphics::Direct2D::D2D1_FEATURE_LEVEL_DEFAULT,
        };
        let rt = unsafe { factory.CreateDCRenderTarget(&props)? };
        let screen_dc = unsafe { GetDC(None) };
        let dc = unsafe { CreateCompatibleDC(Some(screen_dc)) };
        unsafe { ReleaseDC(None, screen_dc) };

        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bmi.bmiHeader.biWidth = w;
        bmi.bmiHeader.biHeight = -h; // top-down
        bmi.bmiHeader.biPlanes = 1;
        bmi.bmiHeader.biBitCount = 32;
        bmi.bmiHeader.biCompression = BI_RGB.0;

        let mut bits: *mut c_void = std::ptr::null_mut();
        let bitmap = unsafe { CreateDIBSection(Some(dc), &bmi, DIB_RGB_COLORS, &mut bits, None, 0)? };
        let old_obj = unsafe { SelectObject(dc, HGDIOBJ(bitmap.0)) };
        let bind = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        unsafe { rt.BindDC(dc, &bind)? };
        Ok(Self {
            dc,
            bitmap,
            old_obj,
            rt,
            width: w,
            height: h,
        })
    }

    pub fn resize(&mut self, factory: &ID2D1Factory, width: i32, height: i32) -> Result<()> {
        let w = width.max(1);
        let h = height.max(1);
        if w == self.width && h == self.height {
            return Ok(());
        }
        *self = Self::new(factory, w, h)?;
        Ok(())
    }

    pub fn render_target(&self) -> ID2D1RenderTarget {
        self.rt.cast().expect("ID2D1DCRenderTarget casts to ID2D1RenderTarget")
    }

    pub fn begin_draw(&self) {
        unsafe {
            self.rt.BeginDraw();
            let clear = D2D1_COLOR_F {
                r: 0.0,
                g: 0.0,
                b: 0.0,
                a: 0.0,
            };
            self.rt.Clear(Some(&clear));
        }
    }

    pub fn end_draw(&self) -> bool {
        unsafe { self.rt.EndDraw(None, None).is_ok() }
    }

    pub fn present(&self, hwnd: HWND, screen_x: i32, screen_y: i32, alpha: u8) {
        let dst = POINT {
            x: screen_x,
            y: screen_y,
        };
        let sz = SIZE {
            cx: self.width,
            cy: self.height,
        };
        let src = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let screen_dc = unsafe { GetDC(None) };
        let _ = unsafe {
            UpdateLayeredWindow(
                hwnd,
                Some(screen_dc),
                Some(&dst),
                Some(&sz),
                Some(self.dc),
                Some(&src),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            )
        };
        unsafe { ReleaseDC(None, screen_dc) };
    }
}

impl Drop for LayeredSurface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old_obj);
            let _ = DeleteObject(HGDIOBJ(self.bitmap.0));
            let _ = DeleteDC(self.dc);
        }
    }
}

/// Solid opaque Direct2D HWND render target used for the playlist side panel.
pub struct PanelSurface {
    rt: ID2D1HwndRenderTarget,
    thumbs: HashMap<String, ID2D1Bitmap>,
}

impl PanelSurface {
    pub fn new(factory: &ID2D1Factory, hwnd: HWND, width: u32, height: u32) -> Result<Self> {
        let props = D2D1_RENDER_TARGET_PROPERTIES {
            dpiX: 96.0,
            dpiY: 96.0,
            ..Default::default()
        };
        let hprops = D2D1_HWND_RENDER_TARGET_PROPERTIES {
            hwnd,
            pixelSize: D2D_SIZE_U {
                width: width.max(1),
                height: height.max(1),
            },
            presentOptions: D2D1_PRESENT_OPTIONS_NONE,
        };
        let rt = unsafe { factory.CreateHwndRenderTarget(&props, &hprops)? };
        Ok(Self {
            rt,
            thumbs: HashMap::new(),
        })
    }

    pub fn resize(&self, width: u32, height: u32) {
        let _ = unsafe {
            self.rt.Resize(&D2D_SIZE_U {
                width: width.max(1),
                height: height.max(1),
            })
        };
    }

    pub fn render_target(&self) -> ID2D1RenderTarget {
        self.rt
            .cast()
            .expect("ID2D1HwndRenderTarget casts to ID2D1RenderTarget")
    }

    pub fn get_or_load_thumb(
        &mut self,
        ctx: &D2DContext,
        key: &str,
        path: &Path,
    ) -> Option<ID2D1Bitmap> {
        if let Some(bmp) = self.thumbs.get(key) {
            return Some(bmp.clone());
        }
        if !path.is_file() {
            return None;
        }
        let rt = self.render_target();
        let bmp = ctx.load_bitmap_from_png(&rt, path)?;
        self.thumbs.insert(key.to_string(), bmp.clone());
        Some(bmp)
    }

    /// Release all cached thumbnail bitmaps when the side panel closes (LST-11).
    pub fn clear_thumbs(&mut self) {
        self.thumbs.clear();
    }

    pub fn begin_draw(&self, bg_hex: u32) {
        unsafe {
            self.rt.BeginDraw();
            let bg = hex_color(bg_hex, 1.0);
            self.rt.Clear(Some(&bg));
        }
    }

    pub fn end_draw(&self) -> bool {
        unsafe { self.rt.EndDraw(None, None).is_ok() }
    }
}
