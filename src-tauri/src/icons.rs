//! Liest das Icon einer .exe und macht daraus ein PNG (als data-URL für die Oberfläche).

use std::ffi::c_void;

use base64::Engine;
use windows::Win32::Foundation::S_OK;
use windows::Win32::Graphics::Gdi::{
    CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO,
    BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP, HGDIOBJ,
};
use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
use windows::Win32::UI::Shell::{SHDefExtractIconW, SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON};
use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, HICON, ICONINFO};
use windows::core::PCWSTR;

use crate::win32::to_wide;

/// Gewünschte Icon-Größe in Pixeln (scharf auch bei Vergrößerung).
pub const ICON_SIZE: u32 = 128;

/// Icon der Datei als `data:image/png;base64,...`
pub fn icon_data_url(path: &str) -> Result<String, String> {
    // Verknüpfungen (.lnk) löst die Shell über COM auf – ohne Anmeldung des Threads schlägt das oft fehl.
    crate::audio_volume::ensure_com();
    if path.starts_with(crate::apps_folder::PREFIX) {
        return crate::apps_folder::icon_data_url(path, ICON_SIZE as i32); // Store-App, Spiel
    }
    let hicon = extract(path)?;
    let url = hicon_data_url(hicon).map_err(|e| format!("Icon von {path}: {e}"));
    // SAFETY: Icon stammt von uns und wird genau einmal freigegeben.
    if let Err(err) = unsafe { DestroyIcon(hicon) } {
        log::warn!("DestroyIcon fehlgeschlagen: {err}");
    }
    url
}

/// Ein vorhandenes Icon-Handle als PNG-data-URL (gibt das Handle NICHT frei).
pub fn hicon_data_url(hicon: HICON) -> Result<String, String> {
    let (width, height, rgba) = icon_to_rgba(hicon)?;
    let png = encode_png(width, height, &rgba)?;
    Ok(format!(
        "data:image/png;base64,{}",
        base64::engine::general_purpose::STANDARD.encode(png)
    ))
}

/// Bitmap mit vormultipliziertem Alpha (so liefert die Shell ihre Bilder) als PNG-data-URL.
pub fn premultiplied_bitmap_data_url(bitmap: HBITMAP) -> Result<String, String> {
    let mut info = BITMAP::default();
    // SAFETY: `info` ist groß genug, Größe wird mitgegeben.
    let ok = unsafe { GetObjectW(HGDIOBJ(bitmap.0), std::mem::size_of::<BITMAP>() as i32, Some(&mut info as *mut BITMAP as *mut c_void)) };
    if ok == 0 {
        return Err("GetObjectW fehlgeschlagen".into());
    }
    let (width, height) = (info.bmWidth, info.bmHeight.abs());
    let bgra = read_bits(bitmap, width, height)?;
    let rgba = unpremultiply(&bgra);
    let png = encode_png(width as u32, height as u32, &rgba)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// BGRA mit vormultipliziertem Alpha → normales RGBA.
fn unpremultiply(bgra: &[u8]) -> Vec<u8> {
    let mut rgba = Vec::with_capacity(bgra.len());
    for p in bgra.as_chunks::<4>().0 {
        let a = p[3] as u32;
        let un = |c: u8| (c as u32 * 255 + a / 2).checked_div(a).map_or(0, |v| v.min(255) as u8);
        rgba.extend_from_slice(&[un(p[2]), un(p[1]), un(p[0]), p[3]]);
    }
    rgba
}

fn extract(path: &str) -> Result<HICON, String> {
    // Verknüpfung: Icon aus der eingetragenen Icon-Datei bzw. dem Ziel holen.
    if path.to_lowercase().ends_with(".lnk")
        && let Some((source, index)) = crate::shortcut::icon_source(path)
        && let Some(icon) = extract_at(&source, index)
    {
        return Ok(icon);
    }
    if let Some(icon) = extract_at(path, 0) {
        return Ok(icon);
    }
    // Plan B: das Icon, das der Explorer anzeigen würde.
    let wide = to_wide(path);
    let mut info = SHFILEINFOW::default();
    // SAFETY: `info` ist groß genug, Größe wird mitgegeben.
    let result = unsafe {
        SHGetFileInfoW(
            PCWSTR(wide.as_ptr()),
            FILE_FLAGS_AND_ATTRIBUTES(0),
            Some(&mut info),
            std::mem::size_of::<SHFILEINFOW>() as u32,
            SHGFI_ICON | SHGFI_LARGEICON,
        )
    };
    if result != 0 && !info.hIcon.0.is_null() {
        Ok(info.hIcon)
    } else {
        Err(format!("Kein Icon in {path} gefunden"))
    }
}

fn extract_at(path: &str, index: i32) -> Option<HICON> {
    let wide = to_wide(path);
    let mut icon = HICON::default();
    // SAFETY: `wide` ist nullterminiert, `icon` ist ein gültiger Ausgabeplatz.
    let hr = unsafe { SHDefExtractIconW(PCWSTR(wide.as_ptr()), index, 0, Some(&mut icon), None, ICON_SIZE) };
    (hr == S_OK && !icon.0.is_null()).then_some(icon)
}

/// Icon → (Breite, Höhe, RGBA-Pixel).
fn icon_to_rgba(icon: HICON) -> Result<(u32, u32, Vec<u8>), String> {
    let mut info = ICONINFO::default();
    // SAFETY: `info` ist ein gültiger Ausgabeplatz.
    unsafe { GetIconInfo(icon, &mut info) }.map_err(|e| format!("GetIconInfo: {e}"))?;
    let result = if info.hbmColor.0.is_null() {
        Err("Schwarzweiß-Icon wird nicht unterstützt".to_string())
    } else {
        bitmap_to_rgba(info.hbmColor, info.hbmMask)
    };
    // SAFETY: GetIconInfo erzeugt Kopien, die wir freigeben müssen.
    unsafe {
        let _ = DeleteObject(HGDIOBJ(info.hbmColor.0));
        let _ = DeleteObject(HGDIOBJ(info.hbmMask.0));
    }
    result
}

fn bitmap_to_rgba(color: HBITMAP, mask: HBITMAP) -> Result<(u32, u32, Vec<u8>), String> {
    let mut bitmap = BITMAP::default();
    // SAFETY: `bitmap` ist groß genug, Größe wird mitgegeben.
    let ok = unsafe {
        GetObjectW(
            HGDIOBJ(color.0),
            std::mem::size_of::<BITMAP>() as i32,
            Some(&mut bitmap as *mut BITMAP as *mut c_void),
        )
    };
    if ok == 0 {
        return Err("GetObjectW fehlgeschlagen".into());
    }
    let (width, height) = (bitmap.bmWidth, bitmap.bmHeight);
    let bgra = read_bits(color, width, height)?;

    // Alte Icons haben keinen Alphakanal, sondern eine Schwarzweiß-Maske.
    let has_alpha = bgra.as_chunks::<4>().0.iter().any(|p| p[3] != 0);
    let mask_bits = if has_alpha { None } else { Some(read_bits(mask, width, height)?) };

    let mut rgba = Vec::with_capacity(bgra.len());
    for (i, p) in bgra.as_chunks::<4>().0.iter().enumerate() {
        let alpha = match &mask_bits {
            None => p[3],
            Some(m) if m[i * 4] == 0 => 255, // schwarz in der Maske = sichtbar
            Some(_) => 0,
        };
        rgba.extend_from_slice(&[p[2], p[1], p[0], alpha]);
    }
    Ok((width as u32, height as u32, rgba))
}

/// Liest die Pixel eines Bitmaps als 32-Bit BGRA, Zeilen von oben nach unten.
fn read_bits(bitmap: HBITMAP, width: i32, height: i32) -> Result<Vec<u8>, String> {
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // negativ = von oben nach unten
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut buffer = vec![0u8; (width * height * 4) as usize];
    // SAFETY: Puffer passt genau zu Breite × Höhe × 4 Byte.
    unsafe {
        let dc = CreateCompatibleDC(None);
        if dc.0.is_null() {
            return Err("CreateCompatibleDC fehlgeschlagen".into());
        }
        let lines = GetDIBits(dc, bitmap, 0, height as u32, Some(buffer.as_mut_ptr() as *mut c_void), &mut info, DIB_RGB_COLORS);
        let _ = DeleteDC(dc);
        if lines == 0 {
            return Err("GetDIBits fehlgeschlagen".into());
        }
    }
    Ok(buffer)
}

fn encode_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| format!("PNG-Kopf: {e}"))?;
    writer.write_image_data(rgba).map_err(|e| format!("PNG-Daten: {e}"))?;
    writer.finish().map_err(|e| format!("PNG-Abschluss: {e}"))?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explorer_icon_is_a_png() {
        let url = icon_data_url(r"C:\Windows\explorer.exe").unwrap();
        assert!(url.starts_with("data:image/png;base64,"));
        assert!(url.len() > 200);
    }

    #[test]
    fn vormultipliziertes_alpha_wird_zurueckgerechnet() {
        // halb durchsichtiges Rot (BGRA vormultipliziert: Rot 128 bei Alpha 128) → volles Rot
        assert_eq!(unpremultiply(&[0, 0, 128, 128]), vec![255, 0, 0, 128]);
        assert_eq!(unpremultiply(&[0, 0, 0, 0]), vec![0, 0, 0, 0]);
    }

    #[test]
    fn missing_file_is_an_error() {
        assert!(icon_data_url(r"C:\gibt\es\nicht.exe").is_err());
    }
}
