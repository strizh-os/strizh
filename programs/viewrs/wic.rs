//! Pictures of phones (HEIC) by the decoder that Windows has. Its two packages, HEIF and HEVC, come with Windows 11.
use std::path::Path;
use windows::{
    core::{Error, Result, HSTRING},
    Win32::{
        Foundation::{E_OUTOFMEMORY, GENERIC_READ},
        Graphics::Imaging::{
            CLSID_WICImagingFactory, GUID_WICPixelFormat32bppRGBA, IWICImagingFactory, WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
        },
        System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED},
    },
};

/// Width, height and RGBA. The decoder turns the picture upright itself.
pub fn decode(path: &Path) -> Result<(u32, u32, Vec<u8>)> {
    unsafe {
        // Already done by somebody on this thread: just as good.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let wic: IWICImagingFactory = CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let file = wic.CreateDecoderFromFilename(&HSTRING::from(path.as_os_str()), None, GENERIC_READ, WICDecodeMetadataCacheOnDemand)?;
        let frame = file.GetFrame(0)?;
        let rgba = wic.CreateFormatConverter()?;
        rgba.Initialize(&frame, &GUID_WICPixelFormat32bppRGBA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
        let (mut w, mut h) = (0, 0);
        rgba.GetSize(&mut w, &mut h)?;
        let size = u64::from(w) * u64::from(h) * 4;
        if size == 0 || size > 2 << 30 {
            return Err(Error::from_hresult(E_OUTOFMEMORY));
        }
        let mut pixels = vec![0; size as usize];
        rgba.CopyPixels(std::ptr::null(), w * 4, &mut pixels)?;
        Ok((w, h, pixels))
    }
}
