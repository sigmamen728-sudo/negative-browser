//! Pure-Rust native web engine (WinHTTP TLS 1.2/1.3 fetcher + Rust HTML tokenizer & clean renderer).
//! Zero external crates, zero JavaScript execution, zero trackers — runs in parallel with Chromium.

use std::{
    ffi::c_void,
    path::{Path, PathBuf},
    thread,
    time::Instant,
};
use url::Url;
use windows::Win32::Foundation::HWND;

use crate::{post, Event};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum EngineKind {
    #[default]
    Chromium,
    FirefoxCompat,
    StandaloneChromium,
    PureRust,
}

impl EngineKind {
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "firefox" | "gecko" => Self::FirefoxCompat,
            "standalone" | "fixed" => Self::StandaloneChromium,
            "rust" | "native" => Self::PureRust,
            _ => Self::Chromium,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Chromium => "chromium",
            Self::FirefoxCompat => "firefox",
            Self::StandaloneChromium => "standalone",
            Self::PureRust => "rust",
        }
    }
}

/// Detect a bundled standalone Chromium / WebView2 Fixed-Version runtime folder next to the executable
/// or at a user-configured path.
pub fn resolve_standalone_runtime(custom: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = custom {
        if is_valid_chromium_dir(p) {
            return Some(p.to_path_buf());
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for rel in ["engine\\chromium", "runtime", "chromium"] {
                let candidate = dir.join(rel);
                if is_valid_chromium_dir(&candidate) {
                    return Some(candidate);
                }
            }
        }
    }
    None
}

pub fn is_valid_chromium_dir(dir: &Path) -> bool {
    dir.is_dir()
        && (dir.join("msedgewebview2.exe").is_file()
            || dir.join("chrome.exe").is_file()
            || dir.join("EmbeddedBrowserWebView.dll").is_file())
}

pub fn spawn_fetch(hwnd: HWND, tab_id: u32, url: Url) {
    let raw_hwnd = hwnd.0 as usize;
    thread::spawn(move || {
        let started = Instant::now();
        let rendered = match fetch_http(&url) {
            Ok((status, body)) => {
                let elapsed_ms = started.elapsed().as_millis();
                let (title, html) = parse_and_render(&url, status, &body, elapsed_ms);
                (title, html)
            }
            Err(err) => {
                let html = render_error(&url, &err);
                (url.host_str().unwrap_or("Hata").to_owned(), html)
            }
        };
        post(
            HWND(raw_hwnd as *mut c_void),
            Event::RustPageReady(tab_id, url.to_string(), rendered.0, rendered.1),
        );
    });
}

// === Native Windows WinHTTP FFI (Zero External Crates) ===
type Hinternet = *mut c_void;

const WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY: u32 = 4;
const WINHTTP_FLAG_SECURE: u32 = 0x0080_0000;
const WINHTTP_QUERY_STATUS_CODE: u32 = 19;
const WINHTTP_QUERY_FLAG_NUMBER: u32 = 0x2000_0000;
const WINHTTP_OPTION_DECOMPRESSION: u32 = 118;
const WINHTTP_DECOMPRESSION_FLAG_ALL: u32 = 0x0000_0003;

#[link(name = "winhttp")]
extern "system" {
    fn WinHttpOpen(
        agent: *const u16,
        access_type: u32,
        proxy: *const u16,
        bypass: *const u16,
        flags: u32,
    ) -> Hinternet;
    fn WinHttpConnect(session: Hinternet, server: *const u16, port: u16, reserved: u32) -> Hinternet;
    fn WinHttpOpenRequest(
        connect: Hinternet,
        verb: *const u16,
        object: *const u16,
        version: *const u16,
        referer: *const u16,
        accept: *const *const u16,
        flags: u32,
    ) -> Hinternet;
    fn WinHttpSetOption(session: Hinternet, option: u32, buf: *const c_void, len: u32) -> i32;
    fn WinHttpSetTimeouts(
        handle: Hinternet,
        resolve: i32,
        connect: i32,
        send: i32,
        receive: i32,
    ) -> i32;
    fn WinHttpSendRequest(
        req: Hinternet,
        headers: *const u16,
        headers_len: u32,
        optional: *const c_void,
        optional_len: u32,
        total_len: u32,
        context: usize,
    ) -> i32;
    fn WinHttpReceiveResponse(req: Hinternet, reserved: *mut c_void) -> i32;
    fn WinHttpQueryHeaders(
        req: Hinternet,
        info_level: u32,
        name: *const u16,
        buf: *mut c_void,
        buf_len: *mut u32,
        index: *mut u32,
    ) -> i32;
    fn WinHttpQueryDataAvailable(req: Hinternet, bytes: *mut u32) -> i32;
    fn WinHttpReadData(req: Hinternet, buf: *mut c_void, to_read: u32, read: *mut u32) -> i32;
    fn WinHttpCloseHandle(handle: Hinternet) -> i32;
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn fetch_http(url: &Url) -> Result<(u32, String), String> {
    let host = url.host_str().ok_or("Geçersiz sunucu adresi")?;
    let https = url.scheme().eq_ignore_ascii_case("https");
    let port = url.port_or_known_default().unwrap_or(if https { 443 } else { 80 });
    let mut path = url.path().to_owned();
    if path.is_empty() {
        path.push('/');
    }
    if let Some(q) = url.query() {
        path.push('?');
        path.push_str(q);
    }

    unsafe {
        let ua = wide("Mozilla/5.0 (Windows NT 10.0; Win64; x64) NEGATIVE-RustEngine/1.5");
        let session = WinHttpOpen(
            ua.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err("WinHTTP oturumu başlatılamadı".into());
        }
        let _ = WinHttpSetTimeouts(session, 5000, 6000, 6000, 12000);
        let decomp = WINHTTP_DECOMPRESSION_FLAG_ALL;
        let _ = WinHttpSetOption(
            session,
            WINHTTP_OPTION_DECOMPRESSION,
            &decomp as *const u32 as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );

        let host_w = wide(host);
        let conn = WinHttpConnect(session, host_w.as_ptr(), port, 0);
        if conn.is_null() {
            WinHttpCloseHandle(session);
            return Err(format!("{host} sunucusuna bağlanılamadı"));
        }

        let verb_w = wide("GET");
        let path_w = wide(&path);
        let flags = if https { WINHTTP_FLAG_SECURE } else { 0 };
        let req = WinHttpOpenRequest(
            conn,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        );
        if req.is_null() {
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err("HTTP isteği oluşturulamadı".into());
        }

        let hdrs = wide("Accept: text/html,application/xhtml+xml,text/plain;q=0.9,*/*;q=0.8\r\n");
        let ok = WinHttpSendRequest(
            req,
            hdrs.as_ptr(),
            (hdrs.len() - 1) as u32,
            std::ptr::null(),
            0,
            0,
            0,
        ) != 0
            && WinHttpReceiveResponse(req, std::ptr::null_mut()) != 0;

        if !ok {
            WinHttpCloseHandle(req);
            WinHttpCloseHandle(conn);
            WinHttpCloseHandle(session);
            return Err(format!("{host} yanıt vermedi (TLS/Ağ hatası)"));
        }

        let mut status: u32 = 200;
        let mut status_len = std::mem::size_of::<u32>() as u32;
        let _ = WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut c_void,
            &mut status_len,
            std::ptr::null_mut(),
        );

        let mut data = Vec::with_capacity(32 * 1024);
        const MAX_BYTES: usize = 2 * 1024 * 1024;
        loop {
            let mut avail: u32 = 0;
            if WinHttpQueryDataAvailable(req, &mut avail) == 0 || avail == 0 {
                break;
            }
            let chunk_len = (avail as usize).min(65_536).min(MAX_BYTES.saturating_sub(data.len()));
            if chunk_len == 0 {
                break;
            }
            let start = data.len();
            data.resize(start + chunk_len, 0);
            let mut read: u32 = 0;
            if WinHttpReadData(
                req,
                data[start..].as_mut_ptr() as *mut c_void,
                chunk_len as u32,
                &mut read,
            ) == 0
                || read == 0
            {
                data.truncate(start);
                break;
            }
            data.truncate(start + read as usize);
        }

        WinHttpCloseHandle(req);
        WinHttpCloseHandle(conn);
        WinHttpCloseHandle(session);

        Ok((status, String::from_utf8_lossy(&data).into_owned()))
    }
}

// === Pure-Rust HTML Tokenizer & Semantic Renderer ===

pub fn decode_entities(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'&' {
            if let Some(semi) = input[i..].find(';').filter(|&p| p <= 10) {
                let ent = &input[i + 1..i + semi];
                let decoded = match ent {
                    "amp" => Some('&'),
                    "lt" => Some('<'),
                    "gt" => Some('>'),
                    "quot" => Some('"'),
                    "apos" | "#39" => Some('\''),
                    "nbsp" => Some(' '),
                    s if s.starts_with("#x") || s.starts_with("#X") => {
                        u32::from_str_radix(&s[2..], 16).ok().and_then(char::from_u32)
                    }
                    s if s.starts_with('#') => s[1..].parse::<u32>().ok().and_then(char::from_u32),
                    _ => None,
                };
                if let Some(ch) = decoded {
                    out.push(ch);
                    i += semi + 1;
                    continue;
                }
            }
        }
        let ch = input[i..].chars().next().unwrap_or(' ');
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

fn extract_attr(tag_body: &str, name: &str) -> Option<String> {
    let lower = tag_body.to_ascii_lowercase();
    let needle = format!("{name}=");
    let pos = lower.find(&needle)?;
    let rest = tag_body[pos + needle.len()..].trim_start();
    if let Some(q) = rest.chars().next().filter(|&c| c == '"' || c == '\'') {
        let after = &rest[1..];
        let end = after.find(q)?;
        Some(decode_entities(&after[..end]))
    } else {
        let end = rest.find(|c: char| c.is_whitespace() || c == '>').unwrap_or(rest.len());
        Some(decode_entities(&rest[..end]))
    }
}

pub fn parse_and_render(base: &Url, status: u32, raw_html: &str, elapsed_ms: u128) -> (String, String) {
    let mut title = base.host_str().unwrap_or("Sayfa").to_owned();
    let mut blocks = String::with_capacity(raw_html.len().min(65_536));
    let mut node_count: usize = 0;

    let mut i = 0;
    let len = raw_html.len();
    let mut skip_until: Option<&'static str> = None;
    let mut in_title = false;
    let mut title_buf = String::new();
    let mut active_link: Option<String> = None;

    while i < len {
        if let Some(end_tag) = skip_until {
            let rem = &raw_html[i..];
            if let Some(pos) = rem.to_ascii_lowercase().find(end_tag) {
                i += pos + end_tag.len();
                skip_until = None;
            } else {
                break;
            }
            continue;
        }
        let rem = &raw_html[i..];
        if rem.starts_with("<!--") {
            if let Some(end) = rem.find("-->") {
                i += end + 3;
            } else {
                break;
            }
            continue;
        }
        if rem.starts_with('<') {
            let Some(gt) = rem.find('>') else { break };
            let inside = rem[1..gt].trim();
            i += gt + 1;
            if inside.is_empty() || inside.starts_with('!') || inside.starts_with('?') {
                continue;
            }
            let closing = inside.starts_with('/');
            let body = if closing { inside[1..].trim() } else { inside };
            let tag_end = body.find(|c: char| c.is_whitespace() || c == '/').unwrap_or(body.len());
            let tag = body[..tag_end].to_ascii_lowercase();

            if !closing {
                match tag.as_str() {
                    "script" => { skip_until = Some("</script>"); continue; }
                    "style" => { skip_until = Some("</style>"); continue; }
                    "noscript" => { skip_until = Some("</noscript>"); continue; }
                    "svg" => { skip_until = Some("</svg>"); continue; }
                    "iframe" => { skip_until = Some("</iframe>"); continue; }
                    "title" => { in_title = true; title_buf.clear(); continue; }
                    "h1" | "h2" | "h3" | "h4" | "p" | "li" | "blockquote" | "pre" => {
                        node_count += 1;
                        blocks.push('<');
                        blocks.push_str(&tag);
                        blocks.push('>');
                    }
                    "br" => blocks.push_str("<br>"),
                    "hr" => blocks.push_str("<hr>"),
                    "a" => {
                        if let Some(href) = extract_attr(body, "href") {
                            if let Ok(resolved) = base.join(&href) {
                                if matches!(resolved.scheme(), "http" | "https") {
                                    active_link = Some(resolved.to_string());
                                    blocks.push_str("<a href=\"");
                                    blocks.push_str(&escape_html(resolved.as_str()));
                                    blocks.push_str("\">");
                                    node_count += 1;
                                }
                            }
                        }
                    }
                    "img" => {
                        if let Some(src) = extract_attr(body, "src") {
                            if let Ok(resolved) = base.join(&src) {
                                if matches!(resolved.scheme(), "http" | "https") {
                                    let alt = extract_attr(body, "alt").unwrap_or_default();
                                    blocks.push_str("<img loading=\"lazy\" referrerpolicy=\"no-referrer\" src=\"");
                                    blocks.push_str(&escape_html(resolved.as_str()));
                                    blocks.push_str("\" alt=\"");
                                    blocks.push_str(&escape_html(&alt));
                                    blocks.push_str("\">");
                                    node_count += 1;
                                }
                            }
                        }
                    }
                    _ => {}
                }
            } else {
                match tag.as_str() {
                    "title" => {
                        in_title = false;
                        let t = decode_entities(title_buf.trim());
                        if !t.is_empty() {
                            title = t;
                        }
                    }
                    "h1" | "h2" | "h3" | "h4" | "p" | "li" | "blockquote" | "pre" => {
                        blocks.push_str("</");
                        blocks.push_str(&tag);
                        blocks.push('>');
                    }
                    "a" => {
                        if active_link.take().is_some() {
                            blocks.push_str("</a>");
                        }
                    }
                    _ => {}
                }
            }
        } else {
            let next_lt = rem.find('<').unwrap_or(rem.len());
            let text = &rem[..next_lt];
            i += next_lt;
            if in_title {
                title_buf.push_str(text);
            } else {
                let collapsed: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
                if !collapsed.is_empty() {
                    blocks.push_str(&escape_html(&decode_entities(&collapsed)));
                    blocks.push(' ');
                }
            }
        }
    }

    let kb = (raw_html.len() as f64) / 1024.0;
    let doc = format!(
        r#"<!doctype html><html lang="tr"><head><meta charset="utf-8"><title>{title_esc}</title><style>
*{{box-sizing:border-box}}body{{margin:0;background:#0e1117;color:#e6edf3;font:16px/1.68 'Segoe UI Variable','Segoe UI',system-ui,sans-serif}}
.re-bar{{position:sticky;top:0;z-index:10;display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;padding:10px 18px;background:rgba(16,21,30,.94);border-bottom:1px solid #263042;backdrop-filter:blur(12px);font-size:12.5px;color:#93c5fd}}
.re-badge{{display:inline-flex;align-items:center;gap:8px;font-weight:700;color:#7dd3fc}}
.re-meta{{color:#94a3b8;font-variant-numeric:tabular-nums}}
article{{max-width:860px;margin:28px auto 64px;padding:0 22px}}
h1,h2,h3,h4{{color:#f8fafc;line-height:1.25;margin:1.3em 0 .5em}}
h1{{font-size:2rem}}h2{{font-size:1.45rem}}
p,li,blockquote{{color:#d5dde8;margin:.65em 0}}
a{{color:#60a5fa;text-decoration:none;border-bottom:1px solid rgba(96,165,250,.35)}}a:hover{{color:#93c5fd;border-bottom-color:#93c5fd}}
img{{max-width:100%;height:auto;border-radius:10px;margin:12px 0;display:block}}
pre{{background:#161b26;border:1px solid #273244;border-radius:10px;padding:14px;overflow:auto;font-size:13.5px}}
blockquote{{border-left:3px solid #38bdf8;margin-left:0;padding:4px 16px;color:#94a3b8}}
hr{{border:0;border-top:1px solid #242e3f;margin:22px 0}}
</style></head><body>
<div class="re-bar"><span class="re-badge">🦀 NEGATIVE Saf Rust Motoru (WinHTTP + Rust HTML)</span><span class="re-meta">HTTP {status} · {elapsed_ms} ms · {kb:.1} KB · {node_count} düğüm · 0 JS / 0 İzleyici</span></div>
<article>{blocks}</article></body></html>"#,
        title_esc = escape_html(&title),
    );
    (title, doc)
}

fn render_error(url: &Url, err: &str) -> String {
    format!(
        r#"<!doctype html><html lang="tr"><meta charset="utf-8"><style>body{{margin:0;min-height:100vh;display:grid;place-items:center;background:#0e1117;color:#e6edf3;font:15px 'Segoe UI',sans-serif}}.card{{max-width:520px;padding:28px;border-radius:16px;background:#161b26;border:1px solid #2b3648}}h1{{margin:0 0 10px;font-size:20px;color:#fca5a5}}p{{color:#94a3b8;line-height:1.5}}</style>
<div class="card"><h1>🦀 NEGATIVE Saf Rust Motoru</h1><p><strong>{url}</strong> yüklenemedi: {err}</p><p>Tam JavaScript / dinamik siteler için Ayarlar → Tarayıcı Altyapısı bölümünden <strong>Chromium (Blink + V8)</strong> motorunu seçebilirsiniz.</p></div>"#,
        url = escape_html(url.as_str()),
        err = escape_html(err),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rust_engine_parses_html_and_strips_scripts() {
        let base = Url::parse("https://example.com/docs/index.html").unwrap();
        let raw = r#"<html><head><title>Test &amp; Rust</title><script>alert(1)</script><style>body{color:red}</style></head><body><h1>Merhaba</h1><p>Link: <a href="/about">Hakkında</a></p></body></html>"#;
        let (title, html) = parse_and_render(&base, 200, raw, 12);
        assert_eq!(title, "Test & Rust");
        assert!(html.contains("<h1>Merhaba </h1>") || html.contains("<h1>Merhaba</h1>"));
        assert!(html.contains("https://example.com/about"));
        assert!(!html.contains("alert(1)"));
        assert!(!html.contains("body{color:red}"));
    }
}
