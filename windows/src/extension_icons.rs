use std::{
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| (b'a'..=b'p').contains(&byte))
}

fn extract_manifest_icons(manifest: &str) -> Vec<String> {
    let mut out = Vec::new();
    for section in ["\"icons\"", "\"default_icon\""] {
        let Some(pos) = manifest.find(section) else { continue };
        let rest = &manifest[pos + section.len()..];
        let Some(open) = rest.find('{') else { continue };
        let body = &rest[open + 1..];
        let Some(close) = body.find('}') else { continue };
        let block = &body[..close];
        // Prefer 48/64/32/128/16px icons in that order
        for size in ["\"48\"", "\"64\"", "\"32\"", "\"128\"", "\"96\"", "\"24\"", "\"16\""] {
            if let Some(sp) = block.find(size) {
                let after = block[sp + size.len()..].trim_start();
                if let Some(after) = after.strip_prefix(':') {
                    let after = after.trim_start();
                    if let Some(s) = after.strip_prefix('"') {
                        if let Some(end) = s.find('"') {
                            let rel = s[..end].replace("\\/", "/").trim_start_matches('/').to_owned();
                            if !rel.is_empty() && !rel.contains("..") {
                                out.push(rel);
                            }
                        }
                    }
                }
            }
        }
    }
    out
}

fn find_icon_in_folder(folder: &Path) -> Option<Vec<u8>> {
    if let Ok(manifest) = std::fs::read_to_string(folder.join("manifest.json")) {
        for rel in extract_manifest_icons(&manifest) {
            if let Some(bytes) = png(&folder.join(&rel)) {
                return Some(bytes);
            }
        }
    }
    let fallbacks = [
        "icon48.png",
        "icon.png",
        "icon128.png",
        "icons/icon48.png",
        "icons/icon64.png",
        "icons/icon128.png",
        "icons/icon.png",
        "images/icon48.png",
        "images/icon128.png",
        "assets/icon48.png",
    ];
    for rel in fallbacks {
        if let Some(bytes) = png(&folder.join(rel)) {
            return Some(bytes);
        }
    }
    None
}

fn find_installed_extension_icon(profile: &Path, id: &str) -> Option<Vec<u8>> {
    let roots = [
        profile.join("EBWebView").join("Default").join("Extensions").join(id),
        profile.join("Default").join("Extensions").join(id),
        profile.join("Extensions").join(id),
    ];
    for root in roots {
        if let Ok(entries) = std::fs::read_dir(&root) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    if let Some(bytes) = find_icon_in_folder(&path) {
                        return Some(bytes);
                    }
                }
            }
        }
        if root.is_dir() {
            if let Some(bytes) = find_icon_in_folder(&root) {
                return Some(bytes);
            }
        }
    }
    None
}

pub fn record(profile: &Path, folder: &Path, id: &str) {
    if !valid_id(id) {
        return;
    }
    let bytes = png(&profile.join("StoreIcons").join(format!("{id}.png")))
        .or_else(|| find_icon_in_folder(folder));
    if let Some(bytes) = bytes {
        let directory = profile.join("StoreIcons");
        if std::fs::create_dir_all(&directory).is_ok() {
            let _ = std::fs::write(directory.join(format!("{id}.png")), bytes);
        }
    }
}

pub fn directory(profile: &Path) -> PathBuf {
    profile.join("StoreIcons")
}

pub fn data_url(profile: &Path, id: &str) -> String {
    if !valid_id(id) {
        return String::new();
    }
    let cache_path = directory(profile).join(format!("{id}.png"));
    let bytes = match png(&cache_path) {
        Some(b) => b,
        None => match find_installed_extension_icon(profile, id) {
            Some(b) => {
                if std::fs::create_dir_all(directory(profile)).is_ok() {
                    let _ = std::fs::write(&cache_path, &b);
                }
                b
            }
            None => return String::new(),
        },
    };
    const DIGITS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(22 + bytes.len().div_ceil(3) * 4);
    output.push_str("data:image/png;base64,");
    for chunk in bytes.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        output.push(DIGITS[(a >> 2) as usize] as char);
        output.push(DIGITS[(((a & 3) << 4) | (b >> 4)) as usize] as char);
        output.push(if chunk.len() >= 2 {
            DIGITS[(((b & 15) << 2) | (c >> 6)) as usize] as char
        } else {
            '='
        });
        output.push(if chunk.len() == 3 {
            DIGITS[(c & 63) as usize] as char
        } else {
            '='
        });
    }
    output
}

fn png(path: &Path) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(262_145).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 262_144
        || bytes.len() < 24
        || !bytes.starts_with(b"\x89PNG\r\n\x1a\n")
        || &bytes[12..16] != b"IHDR"
    {
        return None;
    }
    let dimensions = [16, 20].map(|start| {
        u32::from_be_bytes(bytes[start..start + 4].try_into().unwrap_or([0; 4]))
    });
    dimensions
        .into_iter()
        .all(|size| (1..=1024).contains(&size))
        .then_some(bytes)
}
