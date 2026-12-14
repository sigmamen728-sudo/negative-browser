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

