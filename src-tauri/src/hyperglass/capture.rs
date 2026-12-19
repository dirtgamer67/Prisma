//! Bildschirm mitlesen (Windows.Graphics.Capture), verkleinert auf 1/8 – für das echte Glas.
//!
//! Windows liefert ein Bild nur, wenn sich auf dem Bildschirm etwas ändert (kein Polling).
//! Die Grafikkarte verkleinert es (Mipmaps), nur das kleine Bild wird ausgelesen.
//! Prismas Glas-Fenster sind von der Aufnahme ausgenommen (`WDA_EXCLUDEFROMCAPTURE`),
//! sonst sähe das Glas sich selbst.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use windows::core::{IInspectable, Interface};
use windows::Foundation::TypedEventHandler;
use windows::Graphics::Capture::{Direct3D11CaptureFramePool, GraphicsCaptureItem, GraphicsCaptureSession};
use windows::Graphics::DirectX::Direct3D11::{IDirect3DDevice, IDirect3DSurface};
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Graphics::Direct3D::D3D_DRIVER_TYPE_HARDWARE;
use windows::Win32::Graphics::Direct3D11::{
    D3D11CreateDevice, ID3D11Device, ID3D11DeviceContext, ID3D11ShaderResourceView, ID3D11Texture2D, D3D11_BIND_RENDER_TARGET,
    D3D11_BIND_SHADER_RESOURCE, D3D11_CPU_ACCESS_READ, D3D11_CREATE_DEVICE_BGRA_SUPPORT, D3D11_MAPPED_SUBRESOURCE, D3D11_MAP_READ,
    D3D11_RESOURCE_MISC_GENERATE_MIPS, D3D11_SDK_VERSION, D3D11_TEXTURE2D_DESC, D3D11_USAGE_DEFAULT, D3D11_USAGE_STAGING,
};
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_SAMPLE_DESC};
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::Graphics::Gdi::HMONITOR;
use windows::Win32::System::WinRT::Direct3D11::{CreateDirect3D11DeviceFromDXGIDevice, IDirect3DDxgiInterfaceAccess};
use windows::Win32::System::WinRT::Graphics::Capture::IGraphicsCaptureItemInterop;

/// Mipmap-Stufe, die ausgelesen wird: 3 = 1/8 der Bildschirmgröße.
const LEVEL: u32 = 3;
const FORMAT: DirectXPixelFormat = DirectXPixelFormat::B8G8R8A8UIntNormalized;

/// Verkleinertes Bild (BGRA, Zeile für Zeile ohne Lücken).
pub struct Small {
    pub width: usize,
    pub height: usize,
    pub bgra: Vec<u8>,
    /// Bildschirm-Pixel pro Bild-Pixel.
    pub scale: f32,
}

/// Laufende Aufnahme; endet beim Verwerfen.
pub struct Capture {
    session: GraphicsCaptureSession,
    pool: Direct3D11CaptureFramePool,
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = self.session.Close();
        let _ = self.pool.Close();
    }
}

/// D3D-Geräte sind frei-threaded; das WinRT-Gegenstück trägt nur keine Send-Markierung.
struct SendDevice(IDirect3DDevice);
// SAFETY: Das Gerät wurde ohne D3D11_CREATE_DEVICE_SINGLETHREADED angelegt und wird nur unter dem
// Mutex von `Gpu` benutzt.
unsafe impl Send for SendDevice {}

/// Texturen auf der Grafikkarte für eine Bildschirmgröße.
struct Textures {
    size: (u32, u32),
    mip: ID3D11Texture2D,
    view: ID3D11ShaderResourceView,
    staging: ID3D11Texture2D,
}

struct Gpu {
    /// WinRT-Gegenstück des Geräts (für `Recreate`).
    winrt: SendDevice,
    device: ID3D11Device,
    context: ID3D11DeviceContext,
    textures: Option<Textures>,
    pool_size: SizeInt32,
    last: Option<Instant>,
}

/// Aufnahme des Bildschirms `monitor` starten. `min_gap_ms`: höchstens so oft ein Bild
/// verarbeiten (kann sich während der Aufnahme ändern, z. B. schneller bei Animationen).
pub fn start(monitor: HMONITOR, min_gap_ms: Arc<AtomicU64>, on_frame: impl Fn(Small) + Send + Sync + 'static) -> Result<Capture, String> {
    let (device, context) = create_device()?;
    let winrt_device = winrt_device(&device)?;
    let interop = windows::core::factory::<GraphicsCaptureItem, IGraphicsCaptureItemInterop>().map_err(|e| format!("Bildschirmaufnahme: {e}"))?;
    // SAFETY: gültiges Bildschirm-Handle; liefert das Aufnahme-Objekt für diesen Bildschirm.
    let item: GraphicsCaptureItem = unsafe { interop.CreateForMonitor(monitor) }.map_err(|e| format!("Bildschirmaufnahme: {e}"))?;
    let size = item.Size().map_err(|e| format!("Aufnahme-Größe: {e}"))?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&winrt_device, FORMAT, 2, size).map_err(|e| format!("Bild-Puffer: {e}"))?;
    let session = pool.CreateCaptureSession(&item).map_err(|e| format!("Aufnahme-Sitzung: {e}"))?;
    // Kein gelber Rahmen und kein Mauszeiger im Bild (ältere Windows-Versionen: egal).
    let _ = session.SetIsBorderRequired(false);
    let _ = session.SetIsCursorCaptureEnabled(false);

    let gpu = Mutex::new(Gpu { winrt: SendDevice(winrt_device), device, context, textures: None, pool_size: size, last: None });
    let handler = TypedEventHandler::<Direct3D11CaptureFramePool, IInspectable>::new(move |pool, _| {
        let Some(pool) = pool.as_ref() else { return Ok(()) };
        let frame = pool.TryGetNextFrame()?;
        let Ok(mut gpu) = gpu.lock() else { return Ok(()) };
        let gap = u128::from(min_gap_ms.load(Ordering::Relaxed));
        if gpu.last.is_some_and(|last| last.elapsed().as_millis() < gap) {
            return Ok(()); // zu früh – Bild verwerfen
        }
        gpu.last = Some(Instant::now());
        let content = frame.ContentSize()?;
        if content.Width != gpu.pool_size.Width || content.Height != gpu.pool_size.Height {
            // Auflösung geändert: Puffer anpassen, ab dem nächsten Bild passt es.
            pool.Recreate(&gpu.winrt.0, FORMAT, 2, content)?;
            gpu.pool_size = content;
            return Ok(());
        }
        match read_small(&mut gpu, &frame.Surface()?) {
            Ok(small) => on_frame(small),
            Err(err) => log::error!("Glas-Aufnahme: {err}"),
        }
        Ok(())
    });
    pool.FrameArrived(&handler).map_err(|e| format!("Aufnahme-Ereignis: {e}"))?;
    session.StartCapture().map_err(|e| format!("Aufnahme starten: {e}"))?;
    Ok(Capture { session, pool })
}

fn create_device() -> Result<(ID3D11Device, ID3D11DeviceContext), String> {
    let mut device = None;
    let mut context = None;
    // SAFETY: Standard-Aufruf; die Ausgabe-Zeiger zeigen auf lokale Option-Variablen.
    unsafe {
        D3D11CreateDevice(
            None,
            D3D_DRIVER_TYPE_HARDWARE,
            Default::default(),
            D3D11_CREATE_DEVICE_BGRA_SUPPORT,
            None,
            D3D11_SDK_VERSION,
            Some(&mut device),
            None,
            Some(&mut context),
        )
        .map_err(|e| format!("Grafikkarte: {e}"))?;
    }
    Ok((device.ok_or("Grafikkarte: kein Gerät")?, context.ok_or("Grafikkarte: kein Kontext")?))
}

fn winrt_device(device: &ID3D11Device) -> Result<IDirect3DDevice, String> {
    let dxgi: IDXGIDevice = device.cast().map_err(|e| format!("DXGI: {e}"))?;
    // SAFETY: gültiges DXGI-Gerät; liefert das WinRT-Gegenstück.
    let inspectable = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dxgi) }.map_err(|e| format!("WinRT-Gerät: {e}"))?;
    inspectable.cast().map_err(|e| format!("WinRT-Gerät: {e}"))
}

/// Bild verkleinern (Grafikkarte) und das kleine Bild auslesen.
fn read_small(gpu: &mut Gpu, surface: &IDirect3DSurface) -> Result<Small, String> {
    let access: IDirect3DDxgiInterfaceAccess = surface.cast().map_err(|e| format!("Oberfläche: {e}"))?;
    // SAFETY: Die Oberfläche eines Aufnahme-Bilds ist eine D3D11-Textur.
    let frame: ID3D11Texture2D = unsafe { access.GetInterface() }.map_err(|e| format!("Textur: {e}"))?;
    let mut desc = D3D11_TEXTURE2D_DESC::default();
    // SAFETY: gültige Textur, `desc` ist lokal.
    unsafe { frame.GetDesc(&mut desc) };
    let size = (desc.Width, desc.Height);
    if gpu.textures.as_ref().is_none_or(|t| t.size != size) {
        gpu.textures = Some(create_textures(&gpu.device, size)?);
    }
    let Some(tex) = gpu.textures.as_ref() else { return Err("keine Texturen".into()) };
    let (w, h) = ((size.0 >> LEVEL).max(1) as usize, (size.1 >> LEVEL).max(1) as usize);
    let row = w * 4;
    let mut bgra = vec![0u8; row * h];
    // SAFETY: Alle Ressourcen gehören zu diesem Gerät; Map/Unmap paarweise, gelesen wird nur
    // innerhalb von RowPitch * h Bytes der gemappten Auslese-Textur.
    unsafe {
        gpu.context.CopySubresourceRegion(&tex.mip, 0, 0, 0, 0, &frame, 0, None);
        gpu.context.GenerateMips(&tex.view);
        gpu.context.CopySubresourceRegion(&tex.staging, 0, 0, 0, 0, &tex.mip, LEVEL, None);
        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        gpu.context.Map(&tex.staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped)).map_err(|e| format!("Auslesen: {e}"))?;
        for y in 0..h {
            let src = std::slice::from_raw_parts((mapped.pData as *const u8).add(y * mapped.RowPitch as usize), row);
            bgra[y * row..(y + 1) * row].copy_from_slice(src);
        }
        gpu.context.Unmap(&tex.staging, 0);
    }
    Ok(Small { width: w, height: h, bgra, scale: size.0 as f32 / w as f32 })
}

fn create_textures(device: &ID3D11Device, size: (u32, u32)) -> Result<Textures, String> {
    let base = D3D11_TEXTURE2D_DESC {
        Width: size.0,
        Height: size.1,
        MipLevels: LEVEL + 1,
        ArraySize: 1,
        Format: DXGI_FORMAT_B8G8R8A8_UNORM,
        SampleDesc: DXGI_SAMPLE_DESC { Count: 1, Quality: 0 },
        Usage: D3D11_USAGE_DEFAULT,
        BindFlags: (D3D11_BIND_SHADER_RESOURCE.0 | D3D11_BIND_RENDER_TARGET.0) as u32,
        CPUAccessFlags: 0,
        MiscFlags: D3D11_RESOURCE_MISC_GENERATE_MIPS.0 as u32,
    };
    let staging_desc = D3D11_TEXTURE2D_DESC {
        Width: (size.0 >> LEVEL).max(1),
        Height: (size.1 >> LEVEL).max(1),
        MipLevels: 1,
        Usage: D3D11_USAGE_STAGING,
        BindFlags: 0,
        CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
        MiscFlags: 0,
        ..base
    };
    let (mut mip, mut staging, mut view) = (None, None, None);
    // SAFETY: Beschreibungen sind gültig; Ausgaben in lokale Option-Variablen.
    unsafe {
        device.CreateTexture2D(&base, None, Some(&mut mip)).map_err(|e| format!("Mip-Textur: {e}"))?;
        let mip = mip.as_ref().ok_or("Mip-Textur fehlt")?;
        device.CreateShaderResourceView(mip, None, Some(&mut view)).map_err(|e| format!("Mip-Ansicht: {e}"))?;
        device.CreateTexture2D(&staging_desc, None, Some(&mut staging)).map_err(|e| format!("Auslese-Textur: {e}"))?;
    }
    Ok(Textures {
        size,
        mip: mip.ok_or("Mip-Textur fehlt")?,
        view: view.ok_or("Mip-Ansicht fehlt")?,
        staging: staging.ok_or("Auslese-Textur fehlt")?,
    })
}
