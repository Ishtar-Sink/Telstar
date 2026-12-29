//! Ícone de um executável, em PNG.

use std::{mem, ptr};

use windows_sys::Win32::{
    Graphics::Gdi::{
        CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, BITMAPINFO, BITMAPINFOHEADER,
        BI_RGB, DIB_RGB_COLORS, HBITMAP, HDC,
    },
    UI::WindowsAndMessaging::{DestroyIcon, GetIconInfo, PrivateExtractIconsW, HICON, ICONINFO},
};

/// Lado em pixels: o painel mostra 24, e uma tela a 200% usa todos.
const SIZE: u32 = 48;
/// A API lê sempre um caminho deste tamanho.
const MAX_PATH: usize = 260;

type Pixel = [u8; 4];

/// `path` é o caminho completo do executável. `None` se ele não tem ícone próprio.
pub fn read(path: &[u16]) -> Option<Vec<u8>> {
    let pixels = Icon::extract(path)?.pixels()?;
    encode(&pixels).inspect_err(|error| tracing::warn!(%error, "ícone fora do formato")).ok()
}

struct Icon(HICON);

impl Icon {
    fn extract(path: &[u16]) -> Option<Self> {
        let mut fixed = [0u16; MAX_PATH];
        // Sobra pelo menos um zero no fim.
        fixed[..MAX_PATH - 1].get_mut(..path.len())?.copy_from_slice(path);
        let mut icon = ptr::null_mut();
        let side = SIZE as i32;
        // SAFETY: `fixed` tem o tamanho que a API lê e termina em zero; `icon` recebe um item só.
        unsafe {
            PrivateExtractIconsW(fixed.as_ptr(), 0, side, side, &mut icon, ptr::null_mut(), 1, 0)
        };
        (!icon.is_null()).then_some(Self(icon))
    }

    /// Linhas de cima para baixo, em RGBA.
    fn pixels(&self) -> Option<Vec<Pixel>> {
        let mut info = ICONINFO::default();
        // SAFETY: o ícone está vivo e `info` é um destino válido.
        if unsafe { GetIconInfo(self.0, &mut info) } == 0 {
            return None;
        }
        // `GetIconInfo` cria os dois mapas, e quem chama os apaga.
        let (color, mask) = (Bitmap(info.hbmColor), Bitmap(info.hbmMask));
        let mut pixels = color.read()?;
        for pixel in &mut pixels {
            pixel.swap(0, 2);
        }
        if pixels.iter().all(|pixel| pixel[3] == 0) {
            // Ícone antigo, sem transparência própria: a máscara é branca onde ele não aparece.
            for (pixel, mask) in pixels.iter_mut().zip(mask.read()?) {
                pixel[3] = if mask[0] == 0 { u8::MAX } else { 0 };
            }
        }
        Some(pixels)
    }
}

impl Drop for Icon {
    fn drop(&mut self) {
        // SAFETY: o ícone pertence só a este valor e é apagado uma única vez.
        unsafe { DestroyIcon(self.0) };
    }
}

struct Bitmap(HBITMAP);

impl Bitmap {
    /// Pixels em BGRA.
    fn read(&self) -> Option<Vec<Pixel>> {
        if self.0.is_null() {
            return None;
        }
        let mut pixels = vec![[0; 4]; (SIZE * SIZE) as usize];
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: mem::size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: SIZE as i32,
                // Negativa: a primeira linha é a de cima.
                biHeight: -(SIZE as i32),
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..Default::default()
            },
            ..Default::default()
        };
        let context = Context::new()?;
        // SAFETY: `pixels` tem o tamanho exato descrito em `info`, e o mapa está vivo.
        let lines = unsafe {
            GetDIBits(
                context.0,
                self.0,
                0,
                SIZE,
                pixels.as_mut_ptr().cast(),
                &mut info,
                DIB_RGB_COLORS,
            )
        };
        (lines == SIZE as i32).then_some(pixels)
    }
}

impl Drop for Bitmap {
    fn drop(&mut self) {
        // SAFETY: o mapa pertence só a este valor; a API aceita um nulo.
        unsafe { DeleteObject(self.0) };
    }
}

struct Context(HDC);

impl Context {
    fn new() -> Option<Self> {
        // SAFETY: a API aceita um contexto nulo, que quer dizer a tela.
        let context = unsafe { CreateCompatibleDC(ptr::null_mut()) };
        (!context.is_null()).then_some(Self(context))
    }
}

impl Drop for Context {
    fn drop(&mut self) {
        // SAFETY: o contexto pertence só a este valor e é apagado uma única vez.
        unsafe { DeleteDC(self.0) };
    }
}

fn encode(pixels: &[Pixel]) -> Result<Vec<u8>, png::EncodingError> {
    let mut image = Vec::new();
    let mut encoder = png::Encoder::new(&mut image, SIZE, SIZE);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(pixels.as_flattened())?;
    writer.finish()?;
    Ok(image)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(path: &str) -> Vec<u16> {
        path.encode_utf16().chain([0]).collect()
    }

    #[test]
    fn a_program_icon_becomes_a_visible_image() {
        let folder = std::env::var("SystemRoot").unwrap();
        let image = read(&wide(&format!("{folder}\\explorer.exe"))).unwrap();
        let mut reader = png::Decoder::new(std::io::Cursor::new(image)).read_info().unwrap();
        let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
        let info = reader.next_frame(&mut pixels).unwrap();
        assert_eq!((info.width, info.height), (SIZE, SIZE));
        let alphas = || pixels.iter().skip(3).step_by(4);
        assert!(alphas().any(|alpha| *alpha == 255) && alphas().any(|alpha| *alpha == 0));
    }

    #[test]
    fn a_missing_program_and_a_long_path_have_no_icon() {
        assert!(read(&wide("C:\\nao-existe.exe")).is_none());
        assert!(read(&wide(&"a".repeat(400))).is_none());
    }
}
