//! Extract a small shell icon for an executable or shortcut as a BMP data URL payload
//! (base64 only; the UI prefixes `data:image/bmp;base64,`).
//!
//! Windows-only. On other targets, extraction always returns None.

/// Pull the first quoted path or bare token from a Run command line.
pub fn exe_path_from_command(command: &str) -> Option<String> {
    let cmd = command.trim();
    if cmd.is_empty() {
        return None;
    }
    if let Some(rest) = cmd.strip_prefix('"') {
        let end = rest.find('"')?;
        let path = rest[..end].trim();
        if path.is_empty() {
            return None;
        }
        return Some(path.to_string());
    }
    let path = cmd.split_whitespace().next()?.trim();
    if path.is_empty() {
        return None;
    }
    Some(path.to_string())
}

#[cfg(windows)]
mod win {
    use super::exe_path_from_command;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    fn to_wide(s: &str) -> Vec<u16> {
        std::ffi::OsStr::new(s)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    fn rgba_to_bmp_base64(width: i32, height: i32, rgba: &[u8]) -> Option<String> {
        if width <= 0 || height <= 0 {
            return None;
        }
        let w = width as usize;
        let h = height as usize;
        if rgba.len() < w * h * 4 {
            return None;
        }
        let row_stride = ((w * 3 + 3) / 4) * 4;
        let pixel_size = row_stride * h;
        let file_size = 14 + 40 + pixel_size;
        let mut out = Vec::with_capacity(file_size);
        out.extend_from_slice(b"BM");
        out.extend_from_slice(&(file_size as u32).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&54u32.to_le_bytes());
        out.extend_from_slice(&40u32.to_le_bytes());
        out.extend_from_slice(&(width as i32).to_le_bytes());
        out.extend_from_slice(&(height as i32).to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&24u16.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&(pixel_size as u32).to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        out.extend_from_slice(&0u32.to_le_bytes());
        for y in (0..h).rev() {
            for x in 0..w {
                let i = (y * w + x) * 4;
                out.push(rgba[i + 2]);
                out.push(rgba[i + 1]);
                out.push(rgba[i]);
            }
            let pad = row_stride - w * 3;
            for _ in 0..pad {
                out.push(0);
            }
        }
        Some(base64_encode(&out))
    }

    fn base64_encode(data: &[u8]) -> String {
        const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
        for chunk in data.chunks(3) {
            let a = chunk[0] as u32;
            let b = chunk.get(1).copied().unwrap_or(0) as u32;
            let c = chunk.get(2).copied().unwrap_or(0) as u32;
            let n = (a << 16) | (b << 8) | c;
            out.push(T[((n >> 18) & 63) as usize] as char);
            out.push(T[((n >> 12) & 63) as usize] as char);
            if chunk.len() > 1 {
                out.push(T[((n >> 6) & 63) as usize] as char);
            } else {
                out.push('=');
            }
            if chunk.len() > 2 {
                out.push(T[(n & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
        out
    }

    pub fn extract_file_icon_bmp_base64(path: &str) -> Option<String> {
        use windows_sys::Win32::Foundation::HWND;
        use windows_sys::Win32::Graphics::Gdi::{
            CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject, GetDC, GetDIBits,
            GetObjectW, ReleaseDC, SelectObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
            DIB_RGB_COLORS,
        };
        use windows_sys::Win32::UI::Shell::{
            SHGetFileInfoW, SHFILEINFOW, SHGFI_ICON, SHGFI_SMALLICON,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            DestroyIcon, DrawIconEx, GetIconInfo, ICONINFO, DI_NORMAL,
        };

        let path = path.trim().trim_matches('"');
        if path.is_empty() || !Path::new(path).exists() {
            return None;
        }
        let wide = to_wide(path);
        unsafe {
            let mut info: SHFILEINFOW = std::mem::zeroed();
            let ok = SHGetFileInfoW(
                wide.as_ptr(),
                0,
                &mut info,
                std::mem::size_of::<SHFILEINFOW>() as u32,
                SHGFI_ICON | SHGFI_SMALLICON,
            );
            if ok == 0 || info.hIcon.is_null() {
                return None;
            }
            let hicon = info.hIcon;
            let mut ii: ICONINFO = std::mem::zeroed();
            if GetIconInfo(hicon, &mut ii) == 0 {
                DestroyIcon(hicon);
                return None;
            }
            let mut bm: BITMAP = std::mem::zeroed();
            if GetObjectW(
                ii.hbmColor as _,
                std::mem::size_of::<BITMAP>() as i32,
                &mut bm as *mut _ as *mut _,
            ) == 0
            {
                if !ii.hbmColor.is_null() {
                    DeleteObject(ii.hbmColor as _);
                }
                if !ii.hbmMask.is_null() {
                    DeleteObject(ii.hbmMask as _);
                }
                DestroyIcon(hicon);
                return None;
            }
            let width = bm.bmWidth;
            let height = bm.bmHeight;
            if width <= 0 || height <= 0 || width > 256 || height > 256 {
                if !ii.hbmColor.is_null() {
                    DeleteObject(ii.hbmColor as _);
                }
                if !ii.hbmMask.is_null() {
                    DeleteObject(ii.hbmMask as _);
                }
                DestroyIcon(hicon);
                return None;
            }
            let screen = GetDC(0 as HWND);
            let mem = CreateCompatibleDC(screen);
            let dib = CreateCompatibleBitmap(screen, width, height);
            let old = SelectObject(mem, dib as _);
            let _ = DrawIconEx(mem, 0, 0, hicon, width, height, 0, 0 as _, DI_NORMAL);

            let mut header: BITMAPINFO = std::mem::zeroed();
            header.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
            header.bmiHeader.biWidth = width;
            header.bmiHeader.biHeight = -height; // top-down
            header.bmiHeader.biPlanes = 1;
            header.bmiHeader.biBitCount = 32;
            header.bmiHeader.biCompression = BI_RGB;
            let mut bgra = vec![0u8; (width * height * 4) as usize];
            let got = GetDIBits(
                mem,
                dib,
                0,
                height as u32,
                bgra.as_mut_ptr() as *mut _,
                &mut header,
                DIB_RGB_COLORS,
            );
            SelectObject(mem, old);
            DeleteObject(dib as _);
            DeleteDC(mem);
            ReleaseDC(0 as HWND, screen);
            if !ii.hbmColor.is_null() {
                DeleteObject(ii.hbmColor as _);
            }
            if !ii.hbmMask.is_null() {
                DeleteObject(ii.hbmMask as _);
            }
            DestroyIcon(hicon);
            if got == 0 {
                return None;
            }
            // BGRA -> RGBA
            let mut rgba = vec![0u8; bgra.len()];
            for i in 0..(width * height) as usize {
                let o = i * 4;
                rgba[o] = bgra[o + 2];
                rgba[o + 1] = bgra[o + 1];
                rgba[o + 2] = bgra[o];
                rgba[o + 3] = bgra[o + 3];
            }
            rgba_to_bmp_base64(width, height, &rgba)
        }
    }

    pub fn extract_command_icon_bmp_base64(command: &str) -> Option<String> {
        let path = exe_path_from_command(command)?;
        extract_file_icon_bmp_base64(&path)
    }
}

/// Returns base64 BMP bytes for the shell icon of a command line / path, if available.
pub fn extract_command_icon_bmp_base64(command: &str) -> Option<String> {
    #[cfg(windows)]
    {
        win::extract_command_icon_bmp_base64(command)
    }
    #[cfg(not(windows))]
    {
        let _ = command;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::exe_path_from_command;

    #[test]
    fn parses_quoted_and_bare_paths() {
        assert_eq!(
            exe_path_from_command(r#""C:\Program Files\App\a.exe" --hidden"#).as_deref(),
            Some(r"C:\Program Files\App\a.exe")
        );
        assert_eq!(
            exe_path_from_command(r"C:\Windows\System32\notepad.exe").as_deref(),
            Some(r"C:\Windows\System32\notepad.exe")
        );
    }
}
