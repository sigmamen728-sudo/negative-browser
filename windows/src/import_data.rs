use std::collections::HashSet;
use std::path::{Path, PathBuf};
use windows::Data::Json::{JsonObject, JsonValue, JsonValueType};

#[derive(Clone)]
pub struct DetectedBrowser {
    pub id: String,
    pub name: String,
    pub kind: &'static str, // "chromium" | "firefox"
    pub profile_dir: PathBuf,
    pub bookmarks_count: usize,
    pub extensions_count: usize,
    pub has_history: bool,
    pub account_email: String,
    pub account_name: String,
}

pub struct ImportResult {
    pub browser_name: String,
    pub bookmarks: Vec<(String, String)>, // (title, url)
    pub history: Vec<(String, String)>,   // (title, url)
    pub extension_dirs: Vec<PathBuf>,
    pub account_email: String,
    pub account_name: String,
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = std::fmt::Write::write_fmt(&mut out, format_args!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn scan_browsers() -> Vec<DetectedBrowser> {
    let mut found = Vec::new();
    let local = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let roaming = std::env::var_os("APPDATA").map(PathBuf::from);

    let mut candidates: Vec<(String, &'static str, PathBuf)> = Vec::new();
    if let Some(local) = &local {
        for (brand, rel) in [
            ("Google Chrome", r"Google\Chrome\User Data"),
            ("Microsoft Edge", r"Microsoft\Edge\User Data"),
            ("Brave", r"BraveSoftware\Brave-Browser\User Data"),
            ("Vivaldi", r"Vivaldi\User Data"),
            ("Chromium", r"Chromium\User Data"),
        ] {
            let root = local.join(rel);
            if root.is_dir() {
                for prof in ["Default", "Profile 1", "Profile 2", "Profile 3"] {
                    let dir = root.join(prof);
                    if dir.is_dir() && (dir.join("Bookmarks").is_file() || dir.join("History").is_file() || dir.join("Preferences").is_file()) {
                        let label = if prof == "Default" { brand.to_string() } else { format!("{brand} ({prof})") };
                        candidates.push((label, "chromium", dir));
                    }
                }
            }
        }
    }
    if let Some(roaming) = &roaming {
        for (brand, rel) in [
            ("Opera", r"Opera Software\Opera Stable"),
            ("Opera GX", r"Opera Software\Opera GX Stable"),
        ] {
            let dir = roaming.join(rel);
            if dir.is_dir() && (dir.join("Bookmarks").is_file() || dir.join("History").is_file()) {
                candidates.push((brand.to_string(), "chromium", dir));
            }
        }
        let ff_root = roaming.join(r"Mozilla\Firefox\Profiles");
        if let Ok(entries) = std::fs::read_dir(&ff_root) {
            for entry in entries.flatten() {
                let dir = entry.path();
                if dir.is_dir() && dir.join("places.sqlite").is_file() {
                    let pname = entry.file_name().to_string_lossy().into_owned();
                    candidates.push((format!("Firefox ({pname})"), "firefox", dir));
                }
            }
        }
    }

    for (idx, (name, kind, dir)) in candidates.into_iter().enumerate() {
        let (bookmarks_count, extensions_count, has_history, account_email, account_name) = if kind == "chromium" {
            let bm = read_chromium_bookmarks(&dir).len();
            let exts = list_chromium_extensions(&dir).len();
            let hist = dir.join("History").is_file();
            let (email, aname) = read_chromium_account(&dir);
            (bm, exts, hist, email, aname)
        } else {
            (0, 0, dir.join("places.sqlite").is_file(), String::new(), String::new())
        };
        found.push(DetectedBrowser {
            id: format!("b{idx}"),
            name,
            kind,
            profile_dir: dir,
            bookmarks_count,
            extensions_count,
            has_history,
            account_email,
            account_name,
        });
    }
    found
}

pub fn browsers_to_json(list: &[DetectedBrowser]) -> String {
    let mut out = String::from("[");
    for (i, b) in list.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push('{');
        out.push_str(&format!(
            "\"id\":{},\"name\":{},\"kind\":{},\"bookmarks\":{},\"extensions\":{},\"history\":{},\"email\":{},\"account\":{}",
            json_escape(&b.id),
            json_escape(&b.name),
            json_escape(b.kind),
            b.bookmarks_count,
            b.extensions_count,
            if b.has_history { "true" } else { "false" },
            json_escape(&b.account_email),
            json_escape(&b.account_name),
        ));
        out.push('}');
    }
    out.push(']');
    out
}

pub fn import_result_to_json(res: &ImportResult, installed_exts: usize) -> String {
    let mut out = String::from("{");
    out.push_str(&format!("\"browser\":{},", json_escape(&res.browser_name)));
    out.push_str(&format!("\"email\":{},", json_escape(&res.account_email)));
    out.push_str(&format!("\"account\":{},", json_escape(&res.account_name)));
    out.push_str(&format!("\"extensions\":{},", installed_exts));
    out.push_str("\"bookmarks\":[");
    for (i, (title, url)) in res.bookmarks.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&format!("{{\"title\":{},\"url\":{}}}", json_escape(title), json_escape(url)));
    }
    out.push_str("],\"history\":[");
    for (i, (title, url)) in res.history.iter().enumerate() {
        if i > 0 { out.push(','); }
        out.push_str(&format!("{{\"title\":{},\"url\":{}}}", json_escape(title), json_escape(url)));
    }
    out.push_str("]}");
    out
}

fn read_chromium_bookmarks(profile_dir: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(profile_dir.join("Bookmarks")) else { return Vec::new() };
    let Ok(root) = JsonObject::Parse(&text.into()) else { return Vec::new() };
    let Ok(roots) = root.GetNamedObject(&"roots".into()) else { return Vec::new() };
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    for key in ["bookmark_bar", "other", "synced"] {
        if let Ok(folder) = roots.GetNamedObject(&key.into()) {
            collect_bookmark_node(&folder, &mut items, &mut seen);
        }
    }
    items
}

fn collect_bookmark_node(node: &JsonObject, out: &mut Vec<(String, String)>, seen: &mut HashSet<String>) {
    if out.len() >= 2000 { return; }
    let kind = node.GetNamedString(&"type".into()).map(|s| s.to_string()).unwrap_or_default();
    if kind == "url" {
        let url = node.GetNamedString(&"url".into()).map(|s| s.to_string()).unwrap_or_default();
        if (url.starts_with("https://") || url.starts_with("http://")) && seen.insert(url.clone()) {
            let name = node.GetNamedString(&"name".into()).map(|s| s.to_string()).unwrap_or_default();
            out.push((name, url));
        }
    } else if let Ok(children) = node.GetNamedArray(&"children".into()) {
        if let Ok(len) = children.Size() {
            for i in 0..len {
                if let Ok(child) = children.GetObjectAt(i) {
                    collect_bookmark_node(&child, out, seen);
                }
            }
        }
    }
}

fn read_chromium_account(profile_dir: &Path) -> (String, String) {
    let Ok(text) = std::fs::read_to_string(profile_dir.join("Preferences")) else { return (String::new(), String::new()) };
    let Ok(root) = JsonObject::Parse(&text.into()) else { return (String::new(), String::new()) };
    let mut email = String::new();
    let mut name = String::new();
    if let Ok(arr) = root.GetNamedArray(&"account_info".into()) {
        if let Ok(obj) = arr.GetObjectAt(0) {
            if let Ok(e) = obj.GetNamedString(&"email".into()) { email = e.to_string(); }
            if let Ok(n) = obj.GetNamedString(&"full_name".into()) { name = n.to_string(); }
        }
    }
    if name.is_empty() {
        if let Ok(prof) = root.GetNamedObject(&"profile".into()) {
            if let Ok(n) = prof.GetNamedString(&"name".into()) { name = n.to_string(); }
        }
    }
    (email, name)
}

fn list_chromium_extensions(profile_dir: &Path) -> Vec<(String, PathBuf)> {
    let mut exts = Vec::new();
    let ext_root = profile_dir.join("Extensions");
    let Ok(ids) = std::fs::read_dir(&ext_root) else { return exts };
    for entry in ids.flatten() {
        let id_dir = entry.path();
        if !id_dir.is_dir() { continue; }
        let id = entry.file_name().to_string_lossy().into_owned();
        if id.len() != 32 || !id.bytes().all(|b| (b'a'..=b'p').contains(&b)) { continue; }
        if let Ok(vers) = std::fs::read_dir(&id_dir) {
            let mut candidates: Vec<PathBuf> = vers.flatten()
                .map(|v| v.path())
                .filter(|p| p.is_dir() && p.join("manifest.json").is_file())
                .collect();
            candidates.sort();
            if let Some(latest) = candidates.pop() {
                exts.push((id, latest));
            }
        }
    }
    exts
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dst)?;
    for entry in std::fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else if ty.is_file() {
            let _ = std::fs::copy(entry.path(), target);
        }
    }
    Ok(())
}

fn read_varint(buf: &[u8], pos: &mut usize) -> Option<u64> {
    let mut val = 0u64;
    for i in 0..9 {
        let b = *buf.get(*pos)?;
        *pos += 1;
        if i == 8 {
            val = (val << 8) | (b as u64);
            return Some(val);
        }
        val = (val << 7) | ((b & 0x7F) as u64);
        if b & 0x80 == 0 {
            return Some(val);
        }
    }
    Some(val)
}

fn serial_type_len(st: u64) -> usize {
    match st {
        0 | 8 | 9 => 0,
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        5 => 6,
        6 | 7 => 8,
        n if n >= 12 && n % 2 == 0 => ((n - 12) / 2) as usize,
        n if n >= 13 && n % 2 == 1 => ((n - 13) / 2) as usize,
        _ => 0,
    }
}

/// Pure-Rust SQLite 3 table-leaf page scanner (zero Python, zero external processes).
fn read_sqlite_history(db_path: &Path, is_firefox: bool) -> (Vec<(String, String)>, Vec<(String, String)>) {
    if !db_path.is_file() { return (Vec::new(), Vec::new()); }
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    let tmp = std::env::temp_dir().join(format!("neg-import-{stamp}.sqlite"));
    if std::fs::copy(db_path, &tmp).is_err() { return (Vec::new(), Vec::new()); }
    let bytes = std::fs::read(&tmp).unwrap_or_default();
    let _ = std::fs::remove_file(&tmp);

    if bytes.len() < 100 || !bytes.starts_with(b"SQLite format 3\0") {
        return (Vec::new(), Vec::new());
    }
    let raw_ps = u16::from_be_bytes([bytes[16], bytes[17]]) as usize;
    let page_size = if raw_ps == 1 { 65536 } else if raw_ps >= 512 { raw_ps } else { return (Vec::new(), Vec::new()) };

    let mut history = Vec::new();
    let mut bookmarks = Vec::new();
    let mut seen = HashSet::new();
    let total_pages = bytes.len() / page_size;

    for page_idx in 0..total_pages {
        if history.len() >= 150 { break; }
        let page_start = page_idx * page_size;
        let hdr_off = if page_idx == 0 { 100 } else { 0 };
        if page_start + hdr_off + 8 > bytes.len() { break; }
        let page = &bytes[page_start..page_start + page_size];
        // 0x0D = table B-tree leaf page
        if page[hdr_off] != 0x0D { continue; }
        let cell_count = u16::from_be_bytes([page[hdr_off + 3], page[hdr_off + 4]]) as usize;
        let ptr_start = hdr_off + 8;
        for c in 0..cell_count {
            if ptr_start + c * 2 + 2 > page.len() { break; }
            let cell_off = u16::from_be_bytes([page[ptr_start + c * 2], page[ptr_start + c * 2 + 1]]) as usize;
            if cell_off >= page.len() { continue; }
            let mut p = cell_off;
            let Some(_payload_len) = read_varint(page, &mut p) else { continue };
            let Some(_rowid) = read_varint(page, &mut p) else { continue };
            let rec_start = p;
            let Some(hdr_len) = read_varint(page, &mut p) else { continue };
            let hdr_end = rec_start.saturating_add(hdr_len as usize);
            if hdr_end > page.len() || hdr_end <= p { continue; }
            let mut types = Vec::with_capacity(12);
            while p < hdr_end && types.len() < 16 {
                let Some(st) = read_varint(page, &mut p) else { break };
                types.push(st);
            }
            let mut data_p = hdr_end;
            let mut url = String::new();
            let mut title = String::new();
            for st in types {
                let len = serial_type_len(st);
                if data_p + len > page.len() { break; }
                if st >= 13 && st % 2 == 1 && len > 0 && len < 1024 {
                    if let Ok(s) = std::str::from_utf8(&page[data_p..data_p + len]) {
                        let s = s.trim();
                        if url.is_empty() && (s.starts_with("https://") || s.starts_with("http://")) && !s.contains(' ') {
                            url = s.to_string();
                        } else if !url.is_empty() && title.is_empty() && !s.is_empty() && !s.starts_with("http") && s.chars().all(|ch| !ch.is_control()) {
                            title = s.to_string();
                        }
                    }
                }
                data_p += len;
            }
            if !url.is_empty() && seen.insert(url.clone()) {
                history.push((title.clone(), url.clone()));
                if is_firefox && bookmarks.len() < 80 {
                    bookmarks.push((title, url));
                }
                if history.len() >= 150 { break; }
            }
        }
    }
    (history, bookmarks)
}

pub fn run_import(
    browser: &DetectedBrowser,
    dest_profile: &Path,
    want_bookmarks: bool,
    want_history: bool,
    want_extensions: bool,
) -> ImportResult {
    let mut bookmarks = Vec::new();
    let mut history = Vec::new();
    let mut extension_dirs = Vec::new();

    if browser.kind == "chromium" {
        if want_bookmarks {
            bookmarks = read_chromium_bookmarks(&browser.profile_dir);
        }
        if want_history {
            let (h, _) = read_sqlite_history(&browser.profile_dir.join("History"), false);
            history = h;
        }
        if want_extensions {
            let ext_base = dest_profile.join("ImportedExtensions");
            for (id, src_dir) in list_chromium_extensions(&browser.profile_dir).into_iter().take(25) {
                let dst = ext_base.join(&id);
                let _ = std::fs::remove_dir_all(&dst);
                if copy_dir_recursive(&src_dir, &dst).is_ok() && dst.join("manifest.json").is_file() {
                    extension_dirs.push(dst);
                }
            }
        }
    } else {
        let (h, b) = read_sqlite_history(&browser.profile_dir.join("places.sqlite"), true);
        if want_history { history = h; }
        if want_bookmarks { bookmarks = b; }
    }

    ImportResult {
        browser_name: browser.name.clone(),
        bookmarks,
        history,
        extension_dirs,
        account_email: browser.account_email.clone(),
        account_name: browser.account_name.clone(),
    }
}

pub fn parse_bookmarks_html(path: &Path) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let lower = text.to_lowercase();
    let mut pos = 0usize;
    while let Some(a_rel) = lower[pos..].find("<a ") {
        let a_start = pos + a_rel;
        let Some(tag_end_rel) = lower[a_start..].find('>') else { break };
        let tag_end = a_start + tag_end_rel;
        let tag_lower = &lower[a_start..tag_end];
        let tag_orig = &text[a_start..tag_end];
        if let Some(href_pos) = tag_lower.find("href=\"") {
            let url_start = href_pos + 6;
            if let Some(url_end) = tag_orig[url_start..].find('"') {
                let url = tag_orig[url_start..url_start + url_end].trim().to_string();
                if (url.starts_with("http://") || url.starts_with("https://")) && seen.insert(url.clone()) {
                    let close = lower[tag_end + 1..].find("</a>").map(|r| tag_end + 1 + r).unwrap_or(tag_end + 1);
                    let title = text[tag_end + 1..close].trim().replace("&amp;", "&").replace("&quot;", "\"").replace("&#39;", "'");
                    out.push((title, url));
                    if out.len() >= 2000 { break; }
                }
            }
        }
        pos = tag_end + 1;
    }
    out
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut cols = Vec::new();
    let mut cur = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    cur.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                cur.push(c);
            }
        } else if c == '"' {
            in_quotes = true;
        } else if c == ',' {
            cols.push(std::mem::take(&mut cur));
        } else {
            cur.push(c);
        }
    }
    cols.push(cur);
    cols
}

pub fn parse_passwords_csv(path: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(path) else { return "[]".into() };
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines();
    let Some(header_line) = lines.next() else { return "[]".into() };
    let headers: Vec<String> = parse_csv_line(header_line).into_iter().map(|h| h.trim().to_lowercase()).collect();
    let find_col = |names: &[&str]| headers.iter().position(|h| names.iter().any(|n| h == n));
    let url_idx = find_col(&["url", "origin", "website", "hostname"]).unwrap_or(1);
    let user_idx = find_col(&["username", "user", "login", "email"]).unwrap_or(2);
    let pass_idx = find_col(&["password", "pass"]).unwrap_or(3);
    let name_idx = find_col(&["name", "title", "site"]);

    let mut out = String::from("[");
    let mut count = 0usize;
    for line in lines {
        if line.trim().is_empty() { continue; }
        let cols = parse_csv_line(line);
        let url = cols.get(url_idx).map(|s| s.trim()).unwrap_or("");
        let user = cols.get(user_idx).map(|s| s.trim()).unwrap_or("");
        let pass = cols.get(pass_idx).map(|s| s.trim()).unwrap_or("");
        let name = name_idx.and_then(|i| cols.get(i)).map(|s| s.trim()).unwrap_or("");
        if url.is_empty() && user.is_empty() { continue; }
        if count > 0 { out.push(','); }
        out.push_str(&format!(
            "{{\"name\":{},\"url\":{},\"user\":{},\"pass\":{}}}",
            json_escape(name), json_escape(url), json_escape(user), json_escape(pass)
        ));
        count += 1;
        if count >= 500 { break; }
    }
    out.push(']');
    out
}

#[allow(dead_code)]
fn _keep_json_types(_: JsonValue, _: JsonValueType) {}
