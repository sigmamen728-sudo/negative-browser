use std::{fs, io::Read, path::{Path, PathBuf}};
use url::Url;
use windows::{core::HSTRING, Data::Json::JsonObject};

pub fn valid_id(id: &str) -> bool {
    id.len() == 32 && id.bytes().all(|byte| (b'a'..=b'p').contains(&byte))
}

pub fn remember(profile: &Path, id: &str, folder: &Path) {
    if !valid_id(id) { return; }
    let directory = profile.join("ExtensionSources");
    if fs::create_dir_all(&directory).is_ok() {
        let _ = fs::write(directory.join(id), folder.to_string_lossy().as_bytes());
    }
}

pub struct Entry {
    pub url: Url,
    pub popup: bool,
}

pub fn resolve(profile: &Path, id: &str) -> Option<Entry> {
    if !valid_id(id) { return None; }
    let folder = fs::read_to_string(profile.join("ExtensionSources").join(id))
        .ok().map(PathBuf::from).filter(|path| path.is_absolute())
        .or_else(|| installed_folder(profile, id))
        .or_else(|| old_store_path(profile, id))?;
    let file = fs::File::open(folder.join("manifest.json")).ok()?;
    let mut manifest = String::new();
    file.take(1_048_577).read_to_string(&mut manifest).ok()?;
    if manifest.len() > 1_048_576 { return None; }
    let manifest = JsonObject::Parse(&HSTRING::from(manifest.trim_start_matches('\u{feff}'))).ok()?;
    let base = Url::parse(&format!("chrome-extension://{id}/")).ok()?;
    for (section, key) in [
        ("action","default_popup"),
        ("browser_action","default_popup"),
        ("page_action","default_popup"),
        ("options_ui","page"),
        ("","options_page"),
    ] {
        let object = if section.is_empty() { manifest.clone() } else {
            let Ok(object) = manifest.GetNamedObject(&HSTRING::from(section)) else { continue };
            object
        };
        let Ok(path) = object.GetNamedString(&HSTRING::from(key)) else { continue };
        let path = path.to_string();
        if path.trim().is_empty() { continue; }
        let Some(url) = base.join(&path).ok().filter(|url| {
            is_extension_url(url.as_str(), id) && url.path() != "/"
        }) else { continue; };
        return Some(Entry { url, popup: key == "default_popup" });
    }
    None
}

pub fn is_extension_url(address: &str, id: &str) -> bool {
    Url::parse(address).is_ok_and(|url| {
        url.scheme() == "chrome-extension" && url.host_str() == Some(id) &&
            url.username().is_empty() && url.password().is_none() && url.port().is_none()
    })
}

fn installed_folder(profile: &Path, id: &str) -> Option<PathBuf> {
    let file = fs::File::open(profile.join("EBWebView/Default/Secure Preferences")).ok()?;
    let mut settings = String::new();
    file.take(8_388_609).read_to_string(&mut settings).ok()?;
    if settings.len() > 8_388_608 { return None; }
    let root = JsonObject::Parse(&HSTRING::from(settings)).ok()?;
    let mut node = root;
    for key in ["extensions", "settings", id] {
        node = node.GetNamedObject(&HSTRING::from(key)).ok()?;
    }
    let folder = PathBuf::from(node.GetNamedString(&HSTRING::from("path")).ok()?.to_string());
    folder.is_absolute().then_some(folder)
}

fn find_folder(profile: &Path, id: &str) -> Option<PathBuf> {
    if !valid_id(id) { return None; }
    fs::read_to_string(profile.join("ExtensionSources").join(id))
        .ok().map(PathBuf::from).filter(|path| path.is_absolute())
        .or_else(|| installed_folder(profile, id))
        .or_else(|| old_store_path(profile, id))
}

fn parse_manifest(folder: &Path) -> Option<JsonObject> {
    let file = fs::File::open(folder.join("manifest.json")).ok()?;
    let mut manifest = String::new();
    file.take(1_048_577).read_to_string(&mut manifest).ok()?;
    if manifest.len() > 1_048_576 { return None; }
    JsonObject::Parse(&HSTRING::from(manifest.trim_start_matches('\u{feff}'))).ok()
}

pub fn has_action(folder: &Path) -> bool {
    let Some(manifest) = parse_manifest(folder) else { return false };
    manifest.HasKey(&HSTRING::from("action")).unwrap_or(false)
        || manifest.HasKey(&HSTRING::from("browser_action")).unwrap_or(false)
        || manifest.HasKey(&HSTRING::from("page_action")).unwrap_or(false)
}

fn css_rgb(colors: &JsonObject, key: &str) -> Option<String> {
    let arr = colors.GetNamedArray(&HSTRING::from(key)).ok()?;
    let len = arr.Size().ok()?;
    if len < 3 { return None; }
    let r = (arr.GetNumberAt(0).ok()?.round() as i32).clamp(0, 255);
    let g = (arr.GetNumberAt(1).ok()?.round() as i32).clamp(0, 255);
    let b = (arr.GetNumberAt(2).ok()?.round() as i32).clamp(0, 255);
    if len >= 4 {
        let a = arr.GetNumberAt(3).ok()?;
        let alpha = if a > 1.0 { (a / 255.0).clamp(0.0, 1.0) } else { a.clamp(0.0, 1.0) };
        if alpha < 0.995 {
            return Some(format!("rgba({r},{g},{b},{alpha:.2})"));
        }
    }
    Some(format!("#{r:02x}{g:02x}{b:02x}"))
}

fn encode_b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = *chunk.get(1).unwrap_or(&0) as u32;
        let b2 = *chunk.get(2).unwrap_or(&0) as u32;
        let v = (b0 << 16) | (b1 << 8) | b2;
        out.push(T[((v >> 18) & 63) as usize] as char);
        out.push(T[((v >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((v >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(v & 63) as usize] as char } else { '=' });
    }
    out
}

pub fn extract_theme_from_folder(folder: &Path) -> Option<String> {
    let manifest = parse_manifest(folder)?;
    let theme = manifest.GetNamedObject(&HSTRING::from("theme")).ok()?;
    let mut pairs: Vec<(String, String)> = Vec::new();
    if let Ok(colors) = theme.GetNamedObject(&HSTRING::from("colors")) {
        for (k, out_k) in [
            ("frame", "chrome"),
            ("toolbar", "toolbar"),
            ("ntp_background", "canvas"),
            ("tab_text", "ink"),
            ("tab_background_text", "muted"),
            ("bookmark_text", "bookmark"),
            ("toolbar_button_icon", "accent"),
            ("omnibox_background", "entry"),
            ("omnibox_text", "entryInk"),
        ] {
            if let Some(val) = css_rgb(&colors, k) {
                pairs.push((out_k.to_owned(), val));
            }
        }
    }
    if let Ok(images) = theme.GetNamedObject(&HSTRING::from("images")) {
        if let Ok(rel) = images.GetNamedString(&HSTRING::from("theme_ntp_background")) {
            let rel_s = rel.to_string();
            let img_path = folder.join(rel_s.trim_start_matches(['/', '\\']));
            if img_path.is_file() {
                if let Ok(meta) = fs::metadata(&img_path) {
                    if meta.len() > 0 && meta.len() <= 1_572_864 {
                        if let Ok(bytes) = fs::read(&img_path) {
                            let mime = match img_path.extension().and_then(|e| e.to_str()).map(|s| s.to_ascii_lowercase()).as_deref() {
                                Some("jpg" | "jpeg") => "image/jpeg",
                                Some("webp") => "image/webp",
                                Some("gif") => "image/gif",
                                _ => "image/png",
                            };
                            pairs.push(("ntpImage".to_owned(), format!("data:{mime};base64,{}", encode_b64(&bytes))));
                        }
                    }
                }
            }
        }
    }
    if pairs.is_empty() { return None; }
    let mut json = String::from("{");
    for (idx, (k, v)) in pairs.into_iter().enumerate() {
        if idx > 0 { json.push(','); }
        json.push('"');
        json.push_str(&k);
        json.push_str("\":\"");
        for ch in v.chars() {
            match ch {
                '"' => json.push_str("\\\""),
                '\\' => json.push_str("\\\\"),
                '\n' | '\r' => {}
                c => json.push(c),
            }
        }
        json.push('"');
    }
    json.push('}');
    Some(json)
}

pub fn extract_theme_json(profile: &Path, id: &str) -> Option<String> {
    let folder = find_folder(profile, id)?;
    extract_theme_from_folder(&folder)
}

fn old_store_path(profile: &Path, id: &str) -> Option<PathBuf> {
    let prefix = format!("{id}-");
    fs::read_dir(profile.join("StorePackages")).ok()?
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name();
            let stamp = name.to_str()?.strip_prefix(&prefix)?.parse::<u128>().ok()?;
            entry.path().join("manifest.json").is_file().then(|| (stamp, entry.path()))
        })
        .max_by_key(|(stamp, _)| *stamp)
        .map(|(_, path)| path)
}

