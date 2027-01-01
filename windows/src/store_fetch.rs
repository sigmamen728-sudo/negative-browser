//! Pure-Rust Chrome Web Store CRX3 downloader & unpacker (replaces legacy `store.ps1`).
//! Eliminates PowerShell + C# runtime compilation overhead for instant extension installs.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const MAX_CRX_BYTES: usize = 64 * 1024 * 1024;

fn read_varint(b: &[u8], pos: &mut usize) -> Result<usize, String> {
    let mut n = 0usize;
    for i in 0..5 {
        let v = *b.get(*pos).ok_or("Bozuk CRX başlığı")? as usize;
        *pos += 1;
        if i == 4 && v > 7 {
            return Err("Bozuk CRX varint".into());
        }
        n |= (v & 0x7f) << (7 * i);
        if v < 0x80 {
            return Ok(n);
        }
    }
    Err("Bozuk CRX varint".into())
}

fn proto_field(b: &[u8], wanted: usize) -> Option<&[u8]> {
    let mut pos = 0;
    while pos < b.len() {
        let key = read_varint(b, &mut pos).ok()?;
        if key % 8 != 2 {
            return None;
        }
        let len = read_varint(b, &mut pos).ok()?;
        let end = pos.checked_add(len)?;
        if end > b.len() {
            return None;
        }
        let slice = &b[pos..end];
        pos = end;
        if key / 8 == wanted {
            return Some(slice);
        }
    }
    None
}

fn crx_id_from_bytes(b: &[u8]) -> Option<String> {
    if b.len() < 16 {
        return None;
    }
    let mut s = String::with_capacity(32);
    for &byte in &b[..16] {
        s.push((b'a' + (byte >> 4)) as char);
        s.push((b'a' + (byte & 0x0f)) as char);
    }
    Some(s)
}

fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut rest = json;
    while let Some(pos) = rest.find(&needle) {
        rest = &rest[pos + needle.len()..];
        let after = rest.trim_start().strip_prefix(':')?.trim_start();
        let Some(inner) = after.strip_prefix('"') else {
            continue;
        };
        let mut out = String::new();
        let mut esc = false;
        for ch in inner.chars() {
            if esc {
                out.push(ch);
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                return Some(out);
            } else {
                out.push(ch);
            }
        }
    }
    None
}

pub fn fetch_and_unpack(id: &str, folder: &Path, icons_dir: &Path) -> Result<(PathBuf, String), String> {
    if id.len() != 32 || !id.bytes().all(|b| (b'a'..=b'p').contains(&b)) {
        return Err("Geçersiz eklenti kimliği".into());
    }
    let url = format!(
        "https://clients2.google.com/service/update2/crx?response=redirect&prodversion=145.0.0.0&acceptformat=crx3&x=id%3D{id}%26installsource%3Dondemand%26uc"
    );
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let crx_path = folder.join("_pkg.crx");
    let zip_path = folder.join("_pkg.zip");

    let status = Command::new("curl.exe")
        .args(["-fsSL", "--max-time", "30", "-o", &crx_path.to_string_lossy(), &url])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Mağaza paketi indirilemedi".into());
    }

    let bytes = std::fs::read(&crx_path).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&crx_path);
    if bytes.len() < 16 || bytes.len() > MAX_CRX_BYTES {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Paket boyutu geçersiz".into());
    }
    if &bytes[0..4] != b"Cr24" || u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]) != 3 {
        let _ = std::fs::remove_dir_all(folder);
        return Err("CRX3 formatı gerekli".into());
    }
    let hdr_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
    let zip_offset = 12usize.saturating_add(hdr_len);
    if hdr_len > 1_048_576 || zip_offset >= bytes.len() {
        let _ = std::fs::remove_dir_all(folder);
        return Err("CRX başlığı geçersiz".into());
    }
    let header = &bytes[12..zip_offset];
    if let Some(sh) = proto_field(header, 10000) {
        if let Some(crx_id_raw) = proto_field(sh, 1) {
            if crx_id_from_bytes(crx_id_raw).as_deref() != Some(id) {
                let _ = std::fs::remove_dir_all(folder);
                return Err("Eklenti kimliği eşleşmedi".into());
            }
        }
    }

    std::fs::write(&zip_path, &bytes[zip_offset..]).map_err(|e| e.to_string())?;
    let unpack = Command::new("tar.exe")
        .args(["-xf", &zip_path.to_string_lossy(), "-C", &folder.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&zip_path);
    let _ = std::fs::remove_dir_all(folder.join("_metadata"));
    if !unpack.success() {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Paket açılamadı".into());
    }

    let manifest_raw = std::fs::read_to_string(folder.join("manifest.json"))
        .map_err(|_| "manifest.json bulunamadı".to_owned())?;
    let mut name = extract_json_str(&manifest_raw, "name").unwrap_or_else(|| id.to_owned());
    let version = extract_json_str(&manifest_raw, "version").unwrap_or_else(|| "1.0".to_owned());
    if name.starts_with("__MSG_") && name.ends_with("__") {
        let msg_key = &name[6..name.len() - 2];
        if let Some(locale) = extract_json_str(&manifest_raw, "default_locale") {
            let loc_path = folder.join("_locales").join(locale).join("messages.json");
            if let Ok(loc_raw) = std::fs::read_to_string(loc_path) {
                if let Some(pos) = loc_raw.find(&format!("\"{msg_key}\"")) {
                    if let Some(msg) = extract_json_str(&loc_raw[pos..], "message") {
                        if !msg.is_empty() {
                            name = msg;
                        }
                    }
                }
            }
        }
    }

    /* Best-effort icon extraction for pinned extension toolbar */
    for key in ["48", "32", "64", "128", "default_icon"] {
        if let Some(rel) = extract_json_str(&manifest_raw, key) {
            if rel.to_ascii_lowercase().ends_with(".png") {
                let src = folder.join(&rel);
                if let Ok(meta) = std::fs::metadata(&src) {
                    if meta.len() >= 24 && meta.len() <= 24_576 {
                        let _ = std::fs::create_dir_all(icons_dir);
                        let _ = std::fs::copy(&src, icons_dir.join(format!("{id}.png")));
                        break;
                    }
                }
            }
        }
    }

    Ok((folder.to_path_buf(), format!("{name} {version} | Chrome Web Store")))
}

/// Downloads and unpacks a direct `.crx` URL (CRX3 or CRX2) straight into `folder`
/// without prompting the user for a save location.
pub fn fetch_crx_url(url: &str, folder: &Path, icons_dir: &Path) -> Result<(PathBuf, String), String> {
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err("Geçersiz eklenti adresi".into());
    }
    let _ = std::fs::remove_dir_all(folder);
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let crx_path = folder.join("_pkg.crx");
    let zip_path = folder.join("_pkg.zip");

    let status = Command::new("curl.exe")
        .args(["-fsSL", "--max-time", "30", "-o", &crx_path.to_string_lossy(), url])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    if !status.success() {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Eklenti paketi indirilemedi".into());
    }

    let bytes = std::fs::read(&crx_path).map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&crx_path);
    if bytes.len() < 16 || bytes.len() > MAX_CRX_BYTES {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Paket boyutu geçersiz".into());
    }
    let (zip_offset, derived_id) = if &bytes[0..4] == b"Cr24" {
        let ver = u32::from_le_bytes([bytes[4], bytes[5], bytes[6], bytes[7]]);
        if ver == 3 {
            let hdr_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            let off = 12usize.saturating_add(hdr_len);
            let id = if off < bytes.len() {
                proto_field(&bytes[12..off], 10000)
                    .and_then(|sh| proto_field(sh, 1))
                    .and_then(crx_id_from_bytes)
            } else {
                None
            };
            (off, id)
        } else if ver == 2 {
            let pub_len = u32::from_le_bytes([bytes[8], bytes[9], bytes[10], bytes[11]]) as usize;
            let sig_len = u32::from_le_bytes([bytes[12], bytes[13], bytes[14], bytes[15]]) as usize;
            (16usize.saturating_add(pub_len).saturating_add(sig_len), None)
        } else {
            let _ = std::fs::remove_dir_all(folder);
            return Err("Desteklenmeyen CRX sürümü".into());
        }
    } else if &bytes[0..2] == b"PK" {
        (0, None)
    } else {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Geçersiz CRX/ZIP paketi".into());
    };
    if zip_offset >= bytes.len() {
        let _ = std::fs::remove_dir_all(folder);
        return Err("CRX başlığı geçersiz".into());
    }

    std::fs::write(&zip_path, &bytes[zip_offset..]).map_err(|e| e.to_string())?;
    let unpack = Command::new("tar.exe")
        .args(["-xf", &zip_path.to_string_lossy(), "-C", &folder.to_string_lossy()])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&zip_path);
    let _ = std::fs::remove_dir_all(folder.join("_metadata"));
    if !unpack.success() {
        let _ = std::fs::remove_dir_all(folder);
        return Err("Paket açılamadı".into());
    }

    let manifest_raw = std::fs::read_to_string(folder.join("manifest.json"))
        .map_err(|_| "manifest.json bulunamadı".to_owned())?;
    let name = extract_json_str(&manifest_raw, "name").unwrap_or_else(|| "Eklenti".to_owned());
    let version = extract_json_str(&manifest_raw, "version").unwrap_or_else(|| "1.0".to_owned());
    if let Some(id) = derived_id {
        for key in ["48", "32", "64", "128", "default_icon"] {
            if let Some(rel) = extract_json_str(&manifest_raw, key) {
                if rel.to_ascii_lowercase().ends_with(".png") {
                    let src = folder.join(&rel);
                    if let Ok(meta) = std::fs::metadata(&src) {
                        if meta.len() >= 24 && meta.len() <= 262_144 {
                            let _ = std::fs::create_dir_all(icons_dir);
                            let _ = std::fs::copy(&src, icons_dir.join(format!("{id}.png")));
                            break;
                        }
                    }
                }
            }
        }
    }

    Ok((folder.to_path_buf(), format!("{name} {version}")))
}
