//! Bild eines Glas-Fensters: ein Pixel-Puffer (DIB), der per UpdateLayeredWindowIndirect
//! gezeigt wird – nur der geänderte Bereich wird an Windows übergeben.

use windows::Win32::Foundation::{COLORREF, HWND, POINT, RECT, SIZE};
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, GdiFlush, SelectObject, AC_SRC_ALPHA, AC_SRC_OVER, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION, DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
};
use windows::Win32::UI::WindowsAndMessaging::{UpdateLayeredWindowIndirect, ULW_ALPHA, UPDATELAYEREDWINDOWINFO};

pub struct Surface {
    dc: HDC,
    bitmap: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u8,
    pub width: usize,
    pub height: usize,
}

// SAFETY: Puffer und Gerätekontext werden nur vom Zeichen-Thread benutzt, dem das Surface gehört.
unsafe impl Send for Surface {}

impl Surface {
    pub fn new(width: usize, height: usize) -> Result<Self, String> {
        let info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width as i32,
                biHeight: -(height as i32), // von oben nach unten
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut bits = std::ptr::null_mut();
        // SAFETY: gültige Beschreibung; Windows legt den Puffer an und gibt den Zeiger zurück.
        unsafe {
            let dc = CreateCompatibleDC(None);
            if dc.is_invalid() {
                return Err("Glas: kein Gerätekontext".into());
            }
            let bitmap = match CreateDIBSection(Some(dc), &info, DIB_RGB_COLORS, &mut bits, None, 0) {
                Ok(bitmap) if !bits.is_null() => bitmap,
                result => {
                    let _ = DeleteDC(dc);
                    return Err(format!("Glas-Puffer {width}×{height}: {:?}", result.err()));
                }
            };
            let old = SelectObject(dc, bitmap.into());
            Ok(Self { dc, bitmap, old, bits: bits.cast(), width, height })
        }
    }

    pub fn pixels(&mut self) -> &mut [u8] {
        // SAFETY: Der DIB-Puffer hat genau width * height * 4 Bytes und lebt so lange wie `self`.
        unsafe { std::slice::from_raw_parts_mut(self.bits, self.width * self.height * 4) }
    }

    /// Bereich `area` (links, oben, rechts, unten) am Fenster zeigen.
    pub fn present(&self, hwnd: HWND, area: (usize, usize, usize, usize)) -> Result<(), String> {
        let size = SIZE { cx: self.width as i32, cy: self.height as i32 };
        let source = POINT { x: 0, y: 0 };
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: 255, AlphaFormat: AC_SRC_ALPHA as u8 };
        let dirty = RECT { left: area.0 as i32, top: area.1 as i32, right: area.2 as i32, bottom: area.3 as i32 };
        let info = UPDATELAYEREDWINDOWINFO {
            cbSize: std::mem::size_of::<UPDATELAYEREDWINDOWINFO>() as u32,
            hdcDst: HDC::default(),
            pptDst: std::ptr::null(),
            psize: &size,
            hdcSrc: self.dc,
            pptSrc: &source,
            crKey: COLORREF(0),
            pblend: &blend,
            dwFlags: ULW_ALPHA,
            prcDirty: &dirty,
        };
        // SAFETY: Alle Zeiger zeigen auf lokale Werte, die den Aufruf überleben.
        unsafe {
            let _ = GdiFlush();
            if !UpdateLayeredWindowIndirect(hwnd, &info).as_bool() {
                return Err(format!("Glas zeigen ({}×{}): {}", self.width, self.height, windows::core::Error::from_thread()));
            }
        }
        Ok(())
    }
}

impl Drop for Surface {
    fn drop(&mut self) {
        // SAFETY: eigene GDI-Objekte, in umgekehrter Reihenfolge freigegeben.
        unsafe {
            SelectObject(self.dc, self.old);
            let _ = DeleteObject(self.bitmap.into());
            let _ = DeleteDC(self.dc);
        }
    }
}
