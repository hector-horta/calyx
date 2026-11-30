use crate::be_bytes::{array, be_u32, le_u32};
use std::path::PathBuf;

pub fn parse_binary_cookies(data: &[u8]) -> Option<String> {
    if array(data, 0) != Some(*b"cook") {
        return None;
    }

    let num_pages = be_u32(data, 4)? as usize;
    // Every page size takes 4 bytes: a count beyond that is a corrupt file.
    let mut page_sizes = Vec::with_capacity(num_pages.min(data.len() / 4));
    let mut pos = 8;

    for _ in 0..num_pages {
        page_sizes.push(be_u32(data, pos)? as usize);
        pos += 4;
    }

    for page_size in page_sizes {
        let Some(page) = data.get(pos..pos + page_size) else {
            break;
        };
        pos += page_size;

        if page.len() < 8 || array(page, 0) != Some([0x00, 0x00, 0x01, 0x00]) {
            continue;
        }

        let num_cookies = le_u32(page, 4)? as usize;
        let mut cookie_offsets = Vec::with_capacity(num_cookies.min(page.len() / 4));
        let mut cpos = 8;

        for _ in 0..num_cookies {
            let Some(offset) = le_u32(page, cpos) else {
                break;
            };
            cookie_offsets.push(offset as usize);
            cpos += 4;
        }

        for offset in cookie_offsets {
            let Some(cookie) = page.get(offset..).filter(|c| c.len() >= 32) else {
                continue;
            };
            let size = le_u32(cookie, 0).unwrap_or_default() as usize;
            if size > cookie.len() || size < 32 {
                continue;
            }

            let url_off = le_u32(cookie, 16).unwrap_or_default() as usize;
            let name_off = le_u32(cookie, 20).unwrap_or_default() as usize;
            let val_off = le_u32(cookie, 28).unwrap_or_default() as usize;

            let read_str = |start: usize| -> Option<&str> {
                if start >= size {
                    return None;
                }
                let slice = cookie.get(start..size)?;
                // Up to the first NUL; `split` always yields one piece.
                std::str::from_utf8(slice.split(|&b| b == 0).next().unwrap_or(slice)).ok()
            };

            let name = read_str(name_off).unwrap_or("");
            let domain = read_str(url_off).unwrap_or("");
            let value = read_str(val_off).unwrap_or("");

            if name == "media-user-token"
                && (domain.contains("apple.com") || domain.contains("mzstatic.com"))
                && !value.trim().is_empty()
            {
                return Some(value.to_string());
            }
        }
    }
    None
}

pub fn find_webkit_cookie_files() -> Vec<PathBuf> {
    #[allow(unused_mut)]
    let mut files = Vec::new();
    #[cfg(target_os = "macos")]
    if let Ok(home) = std::env::var("HOME") {
        let h = PathBuf::from(home);
        for sub in [
            // Safari 13+ keeps its cookies in its sandbox container.
            "Library/Containers/com.apple.Safari/Data/Library/Cookies/Cookies.binarycookies",
            "Library/Cookies/Cookies.binarycookies",
            "Library/Application Support/Orion/Defaults/Cookies/Cookies.binarycookies",
        ] {
            let p = h.join(sub);
            if p.is_file() {
                files.push(p);
            }
        }
    }

    #[cfg(target_os = "linux")]
    if let Ok(home) = std::env::var("HOME") {
        let ep = PathBuf::from(home).join(".local/share/epiphany/cookies.sqlite");
        if ep.is_file() {
            files.push(ep);
        }
    }
    files
}

pub fn extract_token_from_webkit() -> Option<String> {
    for path in find_webkit_cookie_files() {
        if path.extension().and_then(|s| s.to_str()) == Some("binarycookies") {
            if let Ok(bytes) = std::fs::read(&path)
                && let Some(token) = parse_binary_cookies(&bytes)
            {
                return Some(token);
            }
        } else if path.extension().and_then(|s| s.to_str()) == Some("sqlite")
            && let Some(token) = crate::login_firefox::extract_token_from_db_file(&path)
        {
            return Some(token);
        }
    }
    None
}

#[cfg(test)]
#[path = "../tests/unit/login_webkit.rs"]
mod tests;
