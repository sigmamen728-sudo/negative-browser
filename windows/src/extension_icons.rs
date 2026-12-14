use std::{fs::File, io::Read, path::{Path, PathBuf}};

fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| (b'a'..=b'p').contains(&byte))
}

pub fn record(profile: &Path, folder: &Path, id: &str) {
    if !valid_id(id) { return; }
    let candidates = [
        profile.join("StoreIcons").join(format!("{id}.png")),
        folder.join("icon.png"),
        folder.join("icons/icon48.png"),
    ];
    if let Some(bytes) = candidates.iter().find_map(|path| png(path)) {
        let directory = profile.join("StoreIcons");
        if std::fs::create_dir_all(&directory).is_ok() {
            let _ = std::fs::write(directory.join(format!("{id}.png")), bytes);
        }
    }
}

pub fn directory(profile: &Path) -> PathBuf { profile.join("StoreIcons") }

pub fn data_url(profile: &Path, id: &str) -> String {
    if !valid_id(id) { return String::new(); }
    let Some(bytes) = png(&directory(profile).join(format!("{id}.png"))) else { return String::new() };
    const DIGITS: &[u8;64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut output = String::with_capacity(22 + bytes.len().div_ceil(3)*4);
    output.push_str("data:image/png;base64,");
    for chunk in bytes.chunks(3) {
        let a = chunk[0];
        let b = chunk.get(1).copied().unwrap_or(0);
        let c = chunk.get(2).copied().unwrap_or(0);
        output.push(DIGITS[(a >> 2) as usize] as char);
        output.push(DIGITS[(((a & 3) << 4) | (b >> 4)) as usize] as char);
        output.push(if chunk.len() >= 2 { DIGITS[(((b & 15) << 2) | (c >> 6)) as usize] as char } else { '=' });
        output.push(if chunk.len() == 3 { DIGITS[(c & 63) as usize] as char } else { '=' });
    }
    output
}

fn png(path: &Path) -> Option<Vec<u8>> {
    let file = File::open(path).ok()?;
    let mut bytes = Vec::new();
    file.take(24_577).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 24_576 || bytes.len() < 24 || !bytes.starts_with(b"\x89PNG\r\n\x1a\n") ||
        &bytes[12..16] != b"IHDR" {
        return None;
    }
    let dimensions = [16, 20].map(|start| u32::from_be_bytes(bytes[start..start+4].try_into().unwrap()));
    dimensions.into_iter().all(|size| (1..=512).contains(&size)).then_some(bytes)
}

