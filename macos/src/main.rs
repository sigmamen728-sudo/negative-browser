#![allow(dead_code, unused_imports, unused_variables)]

#[path = "../../windows/src/ui_assets.rs"]
mod ui_assets;
#[path = "../../windows/src/liquid_glass.rs"]
mod liquid_glass;
#[path = "../../windows/src/crab_intro.rs"]
mod crab_intro;
#[path = "../../windows/src/visual_editor.rs"]
mod visual_editor;
#[path = "../../windows/src/downloads_ui.rs"]
mod downloads_ui;
#[path = "../../windows/src/updater.rs"]
mod updater;

use std::borrow::Cow;
use std::collections::HashSet;
use std::path::PathBuf;
use std::process::Command;
use std::sync::Arc;
use std::time::Instant;

use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder, EventLoopProxy},
    window::{Fullscreen, Theme, Window, WindowBuilder},
};
#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;
#[cfg(not(target_os = "macos"))]
use gtk::prelude::*;
#[cfg(not(target_os = "macos"))]
use tao::platform::unix::WindowExtUnix;
use url::Url;
use wry::http::{header::CONTENT_TYPE, Response};
use wry::{PageLoadEvent, Rect, WebView, WebViewBuilder};
#[cfg(not(target_os = "macos"))]
use wry::WebViewBuilderExtUnix;

const BRAND: &str = "NEGATIVE";

#[cfg(target_os = "macos")]
const CHROME_UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";
#[cfg(not(target_os = "macos"))]
const CHROME_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36";

const GOOGLE_CLEAN_JS: &str = r#"(() => {
  try {
    if (!/(^|\.)google\./i.test(location.hostname)) return;
    const hide = () => {
      document.querySelectorAll('a[href*="google.com/chrome"], [data-ved][jsname] a[href*="/chrome/"], c-wiz a[href*="google.com/chrome"]').forEach(a => {
        const box = a.closest('div[role="dialog"], div[data-ved], .gb_Qd, .gb_Rd, c-wiz, section');
        if (box && box.textContent && /chrome/i.test(box.textContent) && box.getBoundingClientRect().height < 260) {
          box.style.setProperty('display', 'none', 'important');
        }
      });
    };
    hide();
    new MutationObserver(hide).observe(document.documentElement, { childList: true, subtree: true });
  } catch (_) {}
})();"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum PopupKind {
    None,
    Extensions,
    BrowserMenu,
    BookmarksOverflow,
    Downloads,
    Shields,
    Statistics,
    TabMenu { id: u32, x: u32 },
}

enum UserEvent {
    ShellIpc(String),
    PopupIpc(String),
    TitleChanged(u32, String),
    UrlChanged(u32, String),
    LoadState(u32, bool),
    DownloadStarted(u64, String, String),
    DownloadFinished(u64, String, bool),
    UpdateAvailable(String),
    UpdateStatus(String),
    EditorState(String),
}

struct Tab {
    id: u32,
    title: String,
    url: String,
    favicon: String,
    pinned: bool,
    excluded: bool,
    loading: bool,
    load_started: Option<Instant>,
    load_ms: Option<u64>,
    stats_epoch: u64,
    is_settings: bool,
    view: Option<WebView>,
}

struct DownloadItem {
    id: u64,
    name: String,
    path: String,
    state: &'static str,
    received: u64,
    total: u64,
}

#[cfg(target_os = "macos")]
struct HostSurface;

#[cfg(not(target_os = "macos"))]
struct HostSurface {
    base_fixed: gtk::Fixed,
    popup_fixed: gtk::Fixed,
}

impl HostSurface {
    fn new(window: &Window) -> Self {
        #[cfg(target_os = "macos")]
        {
            let _ = window;
            Self
        }
        #[cfg(not(target_os = "macos"))]
        {
            let vbox = window.default_vbox().expect("GTK default_vbox unavailable");
            let overlay = gtk::Overlay::new();
            let base_fixed = gtk::Fixed::new();
            let popup_fixed = gtk::Fixed::new();
            overlay.add(&base_fixed);
            overlay.add_overlay(&popup_fixed);
            overlay.show();
            base_fixed.show();
            popup_fixed.hide();
            vbox.pack_start(&overlay, true, true, 0);
            Self {
                base_fixed,
                popup_fixed,
            }
        }
    }

    fn set_popup_visible(&self, show: bool) {
        #[cfg(not(target_os = "macos"))]
        {
            if show {
                self.popup_fixed.show();
            } else {
                self.popup_fixed.hide();
            }
        }
        #[cfg(target_os = "macos")]
        {
            let _ = show;
        }
    }
}

fn build_child<'a>(
    builder: WebViewBuilder<'a>,
    window: &Window,
    surface: &HostSurface,
    is_popup: bool,
) -> wry::Result<WebView> {
    #[cfg(target_os = "macos")]
    {
        let _ = (surface, is_popup);
        builder.build_as_child(window)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = window;
        let container = if is_popup {
            &surface.popup_fixed
        } else {
            &surface.base_fixed
        };
        builder.build_gtk(container)
    }
}

fn send_js_msg(view: &WebView, msg: &str) {
    if let Ok(encoded) = serde_json::to_string(msg) {
        let _ = view.evaluate_script(&format!("window.__negRecv&&window.__negRecv({encoded});"));
    }
}

fn is_local_host(raw: &str) -> bool {
    let lower = raw.trim().to_ascii_lowercase();
    let host = lower.split('/').next().unwrap_or("");
    let host = host.split(':').next().unwrap_or("");
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]")
        || host.ends_with(".local")
        || host.ends_with(".localhost")
}

fn search_base(engine: &str) -> &'static str {
    match engine.trim().to_ascii_lowercase().as_str() {
        "bing" => "https://www.bing.com/search?q=",
        "duckduckgo" | "ddg" => "https://duckduckgo.com/?q=",
        "brave" => "https://search.brave.com/search?q=",
        "yandex" => "https://yandex.com/search/?text=",
        "startpage" => "https://www.startpage.com/do/search?q=",
        "yahoo" => "https://search.yahoo.com/search?p=",
        _ => "https://www.google.com/search?q=",
    }
}

fn prefs_path() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    #[cfg(target_os = "macos")]
    let dir = home.join("Library").join("Application Support").join("NEGATIVE");
    #[cfg(not(target_os = "macos"))]
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"))
        .join("NEGATIVE");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("negative.settings")
}

fn resolve_input(raw: &str, engine: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() {
        return None;
    }
    if let Ok(u) = Url::parse(s) {
        if matches!(u.scheme(), "http" | "https" | "file" | "about" | "data") {
            return Some(u.to_string());
        }
    }
    if !s.contains(' ') {
        if is_local_host(s) {
            return Some(format!("http://{s}"));
        }
        if s.contains('.') {
            return Some(format!("https://{s}"));
        }
    }
    let q: String = url::form_urlencoded::byte_serialize(s.as_bytes()).collect();
    Some(format!("{}{q}", search_base(engine)))
}

fn favicon_for(url: &str) -> String {
    Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_string))
        .filter(|h| !h.is_empty() && !is_local_host(h))
        .map(|h| format!("https://www.google.com/s2/favicons?sz=32&domain={h}"))
        .unwrap_or_default()
}

fn sanitize_field(s: &str) -> String {
    s.chars()
        .map(|c| if matches!(c, '\t' | '\n' | '\r') { ' ' } else { c })
        .collect()
}

fn downloads_dir() -> PathBuf {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir);
    let dir = home.join("Downloads");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn open_external(target: &str, reveal: bool) {
    #[cfg(target_os = "macos")]
    {
        if reveal {
            let _ = Command::new("open").arg("-R").arg(target).spawn();
        } else {
            let _ = Command::new("open").arg(target).spawn();
        }
    }
    #[cfg(not(target_os = "macos"))]
    {
        let p = if reveal {
            std::path::Path::new(target)
                .parent()
                .and_then(|d| d.to_str())
                .unwrap_or(target)
        } else {
            target
        };
        let _ = Command::new("xdg-open").arg(p).spawn();
    }
}

fn apply_native_backdrop(window: &Window, mode: u8, dark: bool, auto_theme: bool) {
    if auto_theme {
        window.set_theme(None);
    } else {
        window.set_theme(Some(if dark { Theme::Dark } else { Theme::Light }));
    }
    #[cfg(target_os = "macos")]
    {
        use window_vibrancy::{apply_vibrancy, clear_vibrancy, NSVisualEffectMaterial};
        match mode {
            2 | 3 => {
                let _ = apply_vibrancy(window, NSVisualEffectMaterial::HudWindow, None, Some(14.0));
            }
            1 => {
                let _ = apply_vibrancy(window, NSVisualEffectMaterial::UnderWindowBackground, None, Some(14.0));
            }
            _ => {
                let _ = clear_vibrancy(window);
            }
        }
    }
}

fn spawn_update_check(proxy: EventLoopProxy<UserEvent>, manual: bool) {
    std::thread::spawn(move || {
        if manual {
            let _ = proxy.send_event(UserEvent::UpdateStatus("checking".into()));
        }
        let out = Command::new("curl")
            .args([
                "-fsSL",
                "-m",
                "10",
                "-A",
                "NEGATIVE-Browser-Updater",
                "https://api.github.com/repos/sigmamen728-sudo/negative-browser/releases/latest",
            ])
            .output();
        let Ok(out) = out else {
            if manual {
                let _ = proxy.send_event(UserEvent::UpdateStatus("error".into()));
            }
            return;
        };
        if !out.status.success() {
            if manual {
                let _ = proxy.send_event(UserEvent::UpdateStatus("error".into()));
            }
            return;
        }
        let body = String::from_utf8_lossy(&out.stdout);
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&body) else {
            if manual {
                let _ = proxy.send_event(UserEvent::UpdateStatus("error".into()));
            }
            return;
        };
        let tag = val.get("tag_name").and_then(|v| v.as_str()).unwrap_or("");
        let html_url = val
            .get("html_url")
            .and_then(|v| v.as_str())
            .unwrap_or("https://github.com/sigmamen728-sudo/negative-browser/releases/latest");
        if !tag.is_empty() && updater::is_newer(tag, env!("CARGO_PKG_VERSION")) {
            let payload = serde_json::json!({
                "tag": tag,
                "current": env!("CARGO_PKG_VERSION"),
                "url": html_url,
                "downloadUrl": html_url
            })
            .to_string();
            let _ = proxy.send_event(UserEvent::UpdateAvailable(payload));
        } else if manual {
            let _ = proxy.send_event(UserEvent::UpdateStatus("uptodate".into()));
        }
    });
}

fn assemble_shell_html(initial_light: bool) -> Vec<u8> {
    let lg = liquid_glass::shader_bootstrap();
    let ve = visual_editor::shell_bootstrap();
    let ci = crab_intro::shell_bootstrap();
    let up = updater::shell_bootstrap();
    let dl = downloads_ui::shell_bootstrap();

    let platform_css = if cfg!(target_os = "macos") {
        "<style>#winControls{display:none!important}header{padding-left:78px!important;user-select:none;-webkit-user-select:none}body{font-family:-apple-system,BlinkMacSystemFont,'SF Pro Text','SF Pro Display',sans-serif!important}</style>"
    } else {
        "<style>header{user-select:none;-webkit-user-select:none}body{font-family:system-ui,-apple-system,'Ubuntu','Cantarell',sans-serif!important}</style>"
    };

    let init_flag = format!(
        "<script>window.__negSystemLight={};window.__negPlatform='{}';</script>",
        if initial_light { "true" } else { "false" },
        if cfg!(target_os = "macos") { "macos" } else { "linux" }
    );

    let shim_tag = format!("<script>{WEBVIEW_SHIM_JS}</script>");
    let shell_with_shim = ui_assets::SHELL_HTML.replacen(
        "<meta charset=utf-8>",
        &format!("<meta charset=utf-8>{shim_tag}"),
        1,
    );

    let html = format!(
        "{}{}{}{}{}{}{}{}{}{}{}",
        shell_with_shim,
        init_flag,
        platform_css,
        ui_assets::BRAND_HTML,
        lg,
        ve,
        ci,
        up,
        dl,
        ui_assets::ULTIMATE_HTML,
        ui_assets::LAYOUT_HTML
    )
    .replace("__LOCALIZATION__", ui_assets::LOCALIZATION_HTML)
    .replace("__BROWSER_NAME__", BRAND);

    html.into_bytes()
}

const WEBVIEW_SHIM_JS: &str = r#"(() => {
  if (window.__negShimInstalled) return;
  window.__negShimInstalled = true;
  // Safe localStorage polyfill for WebKit custom protocols (prevents SecurityError crash on macOS/Linux)
  try {
    window.localStorage.setItem('__neg_ls_test', '1');
    window.localStorage.removeItem('__neg_ls_test');
  } catch (_) {
    const mem = new Map();
    const fakeStorage = {
      get length() { return mem.size; },
      key(i) { return Array.from(mem.keys())[i] ?? null; },
      getItem(k) { return mem.has(String(k)) ? mem.get(String(k)) : null; },
      setItem(k, v) { mem.set(String(k), String(v)); },
      removeItem(k) { mem.delete(String(k)); },
      clear() { mem.clear(); }
    };
    try { Object.defineProperty(window, 'localStorage', { value: fakeStorage, configurable: true }); } catch (_) {}
  }
  const listeners = [];
  window.chrome = window.chrome || {};
  window.chrome.webview = {
    postMessage: (m) => {
      try {
        window.ipc && window.ipc.postMessage(typeof m === 'string' ? m : JSON.stringify(m));
      } catch (_) {}
    },
    addEventListener: (t, fn) => {
      if (t === 'message' && typeof fn === 'function') listeners.push(fn);
    },
    removeEventListener: (t, fn) => {
      if (t !== 'message') return;
      const i = listeners.indexOf(fn);
      if (i >= 0) listeners.splice(i, 1);
    }
  };
  window.__negRecv = (data) => {
    const ev = { data };
    for (const fn of listeners.slice()) {
      try { fn(ev); } catch (_) {}
    }
  };
  window.addEventListener('DOMContentLoaded', () => {
    const hdr = document.querySelector('header');
    if (hdr) {
      hdr.addEventListener('mousedown', (e) => {
        if (e.button !== 0 || e.detail > 1) return;
        if (e.target.closest('button,input,select,#winControls,.tab')) return;
        window.chrome.webview.postMessage('win-drag');
      });
    }
  });
})();"#;

fn create_tab_webview(
    window: &Window,
    surface: &HostSurface,
    url: &str,
    tab_id: u32,
    bounds: Rect,
    proxy: EventLoopProxy<UserEvent>,
    dl_counter: Arc<std::sync::atomic::AtomicU64>,
) -> wry::Result<WebView> {
    let p_title = proxy.clone();
    let p_load = proxy.clone();
    let p_nav = proxy.clone();
    let p_dl_start = proxy.clone();
    let p_dl_done = proxy.clone();
    let dl_map = Arc::new(std::sync::Mutex::new(std::collections::HashMap::<String, u64>::new()));
    let dl_map2 = dl_map.clone();

    let builder = WebViewBuilder::new()
        .with_url(url)
        .with_user_agent(CHROME_UA)
        .with_bounds(bounds)
        .with_initialization_script(visual_editor::AUTO_RESTORE_SCRIPT)
        .with_initialization_script(GOOGLE_CLEAN_JS)
        .with_document_title_changed_handler(move |title| {
            let _ = p_title.send_event(UserEvent::TitleChanged(tab_id, title));
        })
        .with_navigation_handler(move |next_url| {
            if next_url.starts_with("http://") || next_url.starts_with("https://") || next_url.starts_with("file://") {
                let _ = p_nav.send_event(UserEvent::UrlChanged(tab_id, next_url));
            }
            true
        })
        .with_on_page_load_handler(move |ev, cur_url| {
            match ev {
                PageLoadEvent::Started => {
                    let _ = p_load.send_event(UserEvent::UrlChanged(tab_id, cur_url));
                    let _ = p_load.send_event(UserEvent::LoadState(tab_id, true));
                }
                PageLoadEvent::Finished => {
                    let _ = p_load.send_event(UserEvent::UrlChanged(tab_id, cur_url));
                    let _ = p_load.send_event(UserEvent::LoadState(tab_id, false));
                }
            }
        })
        .with_download_started_handler(move |uri, path| {
            let id = dl_counter.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let fname = path
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|n| !n.is_empty())
                .unwrap_or("download")
                .to_string();
            let dest = downloads_dir().join(&fname);
            let dest_str = dest.to_string_lossy().to_string();
            *path = dest;
            if let Ok(mut m) = dl_map.lock() {
                m.insert(uri, id);
            }
            let _ = p_dl_start.send_event(UserEvent::DownloadStarted(id, fname, dest_str));
            true
        })
        .with_download_completed_handler(move |uri, path, ok| {
            let id = dl_map2
                .lock()
                .ok()
                .and_then(|mut m| m.remove(&uri))
                .unwrap_or(0);
            let dest_str = path
                .as_ref()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let _ = p_dl_done.send_event(UserEvent::DownloadFinished(id, dest_str, ok));
        });

    build_child(builder, window, surface, false)
}

fn main() -> wry::Result<()> {
    #[cfg(not(target_os = "macos"))]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title(BRAND)
        .with_inner_size(LogicalSize::new(1240.0, 820.0))
        .with_min_inner_size(LogicalSize::new(640.0, 360.0))
        .with_transparent(cfg!(target_os = "macos"));
    #[cfg(target_os = "macos")]
    {
        wb = wb
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true);
    }
    #[cfg(not(target_os = "macos"))]
    {
        wb = wb.with_decorations(false).with_resizable(true);
    }
    let window = wb.build(&event_loop).expect("failed to build window");
    let surface = HostSurface::new(&window);
    let initial_light = matches!(window.theme(), Theme::Light);

    let shell_bytes = Arc::new(assemble_shell_html(initial_light));
    let popup_html = ui_assets::EXTENSION_POPUP_HTML.replacen(
        "<meta charset=\"utf-8\">",
        &format!("<meta charset=\"utf-8\"><script>{WEBVIEW_SHIM_JS}</script>"),
        1,
    );
    let popup_bytes = Arc::new(popup_html.into_bytes());

    let sz = window.inner_size().to_logical::<f64>(window.scale_factor());

    let p_shell = proxy.clone();
    let sb = shell_bytes.clone();
    let pb = popup_bytes.clone();
    let shell_builder = WebViewBuilder::new()
        .with_transparent(cfg!(target_os = "macos"))
        .with_initialization_script(WEBVIEW_SHIM_JS)
        .with_custom_protocol("negative".into(), move |_id, req| {
            let path = req.uri().path();
            let body: Vec<u8> = if path.contains("popup") {
                (*pb).clone()
            } else {
                (*sb).clone()
            };
            Response::builder()
                .status(200)
                .header(CONTENT_TYPE, "text/html; charset=utf-8")
                .body(Cow::Owned(body))
                .unwrap()
        })
        .with_url("negative://localhost/shell.html")
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(sz.width, sz.height).into(),
        })
        .with_ipc_handler(move |req| {
            let _ = p_shell.send_event(UserEvent::ShellIpc(req.body().to_string()));
        });
    let shell = build_child(shell_builder, &window, &surface, false)?;
    let _ = shell.focus();

    let p_popup = proxy.clone();
    let pb2 = popup_bytes.clone();
    let popup_builder = WebViewBuilder::new()
        .with_transparent(cfg!(target_os = "macos"))
        .with_visible(false)
        .with_initialization_script(WEBVIEW_SHIM_JS)
        .with_custom_protocol("negpop".into(), move |_id, _req| {
            Response::builder()
                .status(200)
                .header(CONTENT_TYPE, "text/html; charset=utf-8")
                .body(Cow::Owned((*pb2).clone()))
                .unwrap()
        })
        .with_url("negpop://localhost/popup.html")
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(1.0, 1.0).into(),
        })
        .with_ipc_handler(move |req| {
            let _ = p_popup.send_event(UserEvent::PopupIpc(req.body().to_string()));
        });
    let popup = build_child(popup_builder, &window, &surface, true).ok();

    let mut tabs = vec![Tab {
        id: 1,
        title: "Yeni sekme".into(),
        url: String::new(),
        favicon: String::new(),
        pinned: false,
        excluded: false,
        loading: false,
        load_started: None,
        load_ms: None,
        stats_epoch: 1,
        is_settings: false,
        view: None,
    }];
    let mut active: usize = 0;
    let mut next_id: u32 = 2;
    let mut closed: Vec<String> = Vec::new();
    let mut excluded_hosts: HashSet<String> = HashSet::new();
    let mut bookmarks_bar = true;
    let mut search_engine = "google".to_string();
    let mut overlay = false;
    let mut editor = false;
    let mut chromeless = false;
    let mut focus_mode = false;
    let mut popup_kind = PopupKind::None;
    let mut last_state = String::new();
    let mut pages_loaded: u64 = 0;
    let mut total_load_ms: u64 = 0;
    let mut downloads: Vec<DownloadItem> = Vec::new();
    let dl_counter = Arc::new(std::sync::atomic::AtomicU64::new(1));

    fn page_bounds(window: &Window, bookmarks: bool, chromeless: bool, editor: bool, focus: bool) -> Rect {
        let s = window.inner_size().to_logical::<f64>(window.scale_factor());
        let top = if chromeless {
            0.0
        } else if focus {
            42.0
        } else if bookmarks {
            122.0
        } else {
            90.0
        };
        let mut left = 0.0;
        let mut right = s.width;
        if editor && !chromeless && s.width > 740.0 {
            left += 240.0;
            right -= 260.0;
        }
        Rect {
            position: LogicalPosition::new(left, top).into(),
            size: LogicalSize::new((right - left).max(1.0), (s.height - top).max(1.0)).into(),
        }
    }

    let layout = |window: &Window,
                  surface: &HostSurface,
                  shell: &WebView,
                  popup: &Option<WebView>,
                  tabs: &[Tab],
                  active: usize,
                  bookmarks: bool,
                  overlay: bool,
                  editor: bool,
                  chromeless: bool,
                  focus: bool,
                  popup_kind: PopupKind| {
        let s = window.inner_size().to_logical::<f64>(window.scale_factor());
        let is_home = tabs.get(active).map(|t| t.view.is_none() || t.is_settings).unwrap_or(true);
        let top = if chromeless {
            0.0
        } else if focus {
            42.0
        } else if bookmarks {
            122.0
        } else {
            90.0
        };
        let shell_h = if is_home || overlay || editor { s.height } else { top };
        let _ = shell.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(s.width.max(1.0), shell_h.max(1.0)).into(),
        });
        let pb = page_bounds(window, bookmarks, chromeless, editor, focus);
        for (i, t) in tabs.iter().enumerate() {
            if let Some(v) = &t.view {
                let show = i == active && !overlay && !t.is_settings;
                let _ = v.set_visible(show);
                if show {
                    let _ = v.set_bounds(pb);
                }
            }
        }
        if let Some(pv) = popup {
            if popup_kind == PopupKind::None {
                let _ = pv.set_visible(false);
                surface.set_popup_visible(false);
            } else {
                let (w, h, ptop, right): (f64, f64, f64, f64) = match popup_kind {
                    PopupKind::Extensions => (350.0, 360.0, 88.0, 8.0),
                    PopupKind::BrowserMenu => (286.0, 440.0, 88.0, 8.0),
                    PopupKind::BookmarksOverflow => (310.0, 388.0, 120.0, 8.0),
                    PopupKind::Downloads => (372.0, 410.0, 88.0, 92.0),
                    PopupKind::Shields => (340.0, 415.0, 88.0, 136.0),
                    PopupKind::Statistics => (350.0, 415.0, 88.0, 47.0),
                    PopupKind::TabMenu { .. } => (250.0, 232.0, 40.0, 8.0),
                    PopupKind::None => (1.0, 1.0, 0.0, 0.0),
                };
                let w = w.min((s.width - 16.0).max(1.0));
                let h = h.min((s.height - ptop - 8.0).max(1.0));
                let max_x = (s.width - w - right).max(8.0);
                let x = match popup_kind {
                    PopupKind::TabMenu { x, .. } => (x as f64).clamp(4.0, max_x.max(4.0)),
                    _ => max_x.min((s.width - w - 8.0).max(8.0)),
                };
                let _ = pv.set_bounds(Rect {
                    position: LogicalPosition::new(x, ptop).into(),
                    size: LogicalSize::new(w, h).into(),
                });
                let _ = pv.set_visible(true);
                surface.set_popup_visible(true);
            }
        }
    };

    let sync_popup = |shell: &WebView, kind: PopupKind| {
        match kind {
            PopupKind::Extensions => send_js_msg(shell, "extpopup-sync"),
            PopupKind::BrowserMenu => send_js_msg(shell, "menu-sync"),
            PopupKind::BookmarksOverflow => send_js_msg(shell, "bookmarks-more-sync"),
            PopupKind::Downloads => send_js_msg(shell, "downloads-sync"),
            PopupKind::Shields => send_js_msg(shell, "shields-sync"),
            PopupKind::Statistics => send_js_msg(shell, "stats-sync"),
            PopupKind::TabMenu { id, .. } => send_js_msg(shell, &format!("tab-menu-sync:{id}")),
            PopupKind::None => {}
        }
    };

    let publish_downloads = |shell: &WebView, downloads: &[DownloadItem]| {
        let arr: Vec<serde_json::Value> = downloads
            .iter()
            .rev()
            .map(|d| {
                serde_json::json!({
                    "id": d.id,
                    "name": d.name,
                    "path": d.path,
                    "state": d.state,
                    "received": d.received,
                    "total": d.total
                })
            })
            .collect();
        if let Ok(s) = serde_json::to_string(&arr) {
            send_js_msg(shell, &format!("downloads-list:{s}"));
        }
    };

    let refresh = |shell: &WebView,
                   tabs: &[Tab],
                   active: usize,
                   pages_loaded: u64,
                   total_load_ms: u64,
                   last_state: &mut String| {
        let is_home = tabs.get(active).map(|t| t.view.is_none() || t.is_settings).unwrap_or(true);
        let mut data = url::form_urlencoded::Serializer::new(String::new());
        data.append_pair("home", if is_home { "1" } else { "0" });
        data.append_pair("stats", &format!("{pages_loaded}|{total_load_ms}|0"));
        data.append_pair("failed", "0");
        data.append_pair("blocked", "0");
        for (i, t) in tabs.iter().enumerate() {
            let mut flags = String::new();
            if i == active { flags.push('a'); }
            if t.pinned { flags.push('p'); }
            if t.loading { flags.push('l'); }
            if t.excluded { flags.push('x'); }
            let ms = t.load_ms.map(|m| m.to_string()).unwrap_or_default();
            let row = format!(
                "{}\t{}\t{}\t{}\t{}\t{}\t{}",
                t.id,
                flags,
                sanitize_field(&t.title),
                sanitize_field(&t.url),
                sanitize_field(&t.favicon),
                ms,
                t.stats_epoch
            );
            data.append_pair("tab", &row);
        }
        let msg = data.finish();
        if msg != *last_state {
            send_js_msg(shell, &msg);
            *last_state = msg;
        }
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                layout(&window, &surface, &shell, &popup, &tabs, active, bookmarks_bar, overlay, editor, chromeless, focus_mode, popup_kind);
            }
            Event::WindowEvent { event: WindowEvent::ThemeChanged(theme), .. } => {
                let is_light = matches!(theme, Theme::Light);
                let _ = shell.evaluate_script(&format!(
                    "window.__negSetSystemTheme&&window.__negSetSystemTheme({is_light});"
                ));
            }
            Event::UserEvent(UserEvent::TitleChanged(id, title)) => {
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                    if !title.trim().is_empty() && !t.is_settings {
                        t.title = title;
                    }
                }
                refresh(&shell, &tabs, active, pages_loaded, total_load_ms, &mut last_state);
            }
            Event::UserEvent(UserEvent::UrlChanged(id, u)) => {
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                    if !t.is_settings {
                        t.url = u.clone();
                        t.favicon = favicon_for(&u);
                    }
                }
                refresh(&shell, &tabs, active, pages_loaded, total_load_ms, &mut last_state);
            }
            Event::UserEvent(UserEvent::LoadState(id, loading)) => {
                if let Some(t) = tabs.iter_mut().find(|t| t.id == id) {
                    t.loading = loading;
                    if loading {
                        t.load_started = Some(Instant::now());
                        t.stats_epoch += 1;
                    } else {
                        if let Some(started) = t.load_started.take() {
                            let ms = started.elapsed().as_millis() as u64;
                            t.load_ms = Some(ms);
                            pages_loaded += 1;
                            total_load_ms += ms;
                        }
                        if editor {
                            if let Some(v) = &t.view {
                                let _ = v.evaluate_script(visual_editor::PAGE_EDITOR_SCRIPT);
                            }
                        }
                    }
                }
                refresh(&shell, &tabs, active, pages_loaded, total_load_ms, &mut last_state);
            }
            Event::UserEvent(UserEvent::DownloadStarted(id, name, path)) => {
                downloads.push(DownloadItem {
                    id,
                    name: name.clone(),
                    path: path.clone(),
                    state: "progress",
                    received: 0,
                    total: 0,
                });
                let live = serde_json::json!({
                    "id": id, "name": name, "path": path, "state": "progress", "received": 0, "total": 0
                });
                send_js_msg(&shell, &format!("download-live:{live}"));
                publish_downloads(&shell, &downloads);
                popup_kind = PopupKind::Downloads;
                sync_popup(&shell, popup_kind);
                layout(&window, &surface, &shell, &popup, &tabs, active, bookmarks_bar, overlay, editor, chromeless, focus_mode, popup_kind);
            }
            Event::UserEvent(UserEvent::DownloadFinished(id, path, ok)) => {
                if let Some(d) = downloads.iter_mut().find(|d| d.id == id) {
                    if !path.is_empty() {
                        d.path = path.clone();
                    }
                    let sz = std::fs::metadata(&d.path).map(|m| m.len()).unwrap_or(0);
                    d.received = sz;
                    d.total = sz;
                    d.state = if ok { "completed" } else { "interrupted" };
                    let live = serde_json::json!({
                        "id": d.id, "name": d.name, "path": d.path, "state": d.state, "received": sz, "total": sz
                    });
                    send_js_msg(&shell, &format!("download-live:{live}"));
                }
                publish_downloads(&shell, &downloads);
            }
            Event::UserEvent(UserEvent::UpdateAvailable(raw)) => {
                send_js_msg(&shell, &format!("update-available:{raw}"));
            }
            Event::UserEvent(UserEvent::UpdateStatus(st)) => {
                send_js_msg(&shell, &format!("update-status:{st}"));
            }
            Event::UserEvent(UserEvent::EditorState(raw)) => {
                send_js_msg(&shell, &format!("editor-state:{raw}"));
            }
            Event::UserEvent(UserEvent::ShellIpc(cmd)) | Event::UserEvent(UserEvent::PopupIpc(cmd)) => {
                let (op, arg) = cmd.split_once(' ').unwrap_or((cmd.as_str(), ""));
                let mut ids = arg.split_whitespace().filter_map(|v| v.parse::<u32>().ok());
                let ix = ids.next().and_then(|id| tabs.iter().position(|t| t.id == id));

                match op {
                    "ready" => {
                        last_state.clear();
                        let _ = shell.focus();
                        send_js_msg(&shell, "memory:0");
                        publish_downloads(&shell, &downloads);
                        spawn_update_check(proxy.clone(), false);
                    }
                    "init" => {
                        let saved = std::fs::read_to_string(prefs_path()).unwrap_or_default();
                        send_js_msg(&shell, &format!("prefs:{saved}"));
                    }
                    "prefs" => {
                        if arg.len() < 2_000_000 {
                            let _ = std::fs::write(prefs_path(), arg);
                        }
                        return;
                    }
                    "open" => {
                        if let Some(target) = resolve_input(arg, &search_engine) {
                            let id = next_id;
                            next_id += 1;
                            let pb = page_bounds(&window, bookmarks_bar, chromeless, editor, focus_mode);
                            let v = create_tab_webview(&window, &surface, &target, id, pb, proxy.clone(), dl_counter.clone()).ok();
                            tabs.push(Tab {
                                id,
                                title: target.clone(),
                                url: target.clone(),
                                favicon: favicon_for(&target),
                                pinned: false,
                                excluded: false,
                                loading: true,
                                load_started: Some(Instant::now()),
                                load_ms: None,
                                stats_epoch: 1,
                                is_settings: false,
                                view: v,
                            });
                            active = tabs.len() - 1;
                            overlay = false;
                            popup_kind = PopupKind::None;
                        }
                    }
                    "win-close" => {
                        *control_flow = ControlFlow::Exit;
                        return;
                    }
                    "win-min" => {
                        window.set_minimized(true);
                        return;
                    }
                    "win-max" => {
                        if window.fullscreen().is_some() {
                            window.set_fullscreen(None);
                            chromeless = false;
                        } else {
                            window.set_maximized(!window.is_maximized());
                        }
                    }
                    "win-drag" => {
                        let _ = window.drag_window();
                        return;
                    }
                    "fullscreen" => {
                        if window.fullscreen().is_some() {
                            window.set_fullscreen(None);
                            chromeless = false;
                        } else {
                            window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            chromeless = true;
                        }
                    }
                    "backdrop" => {
                        let mut parts = arg.split_whitespace();
                        let mode = match parts.next().unwrap_or("classic") {
                            "mica-alt" => 3u8,
                            "liquid" | "acrylic" => 2u8,
                            "fluent" | "mica" => 1u8,
                            _ => 0u8,
                        };
                        let dark = parts.next().unwrap_or("1") != "0";
                        let auto_theme = parts.next().unwrap_or("1") == "1";
                        apply_native_backdrop(&window, mode, dark, auto_theme);
                        return;
                    }
                    "bookmarks" => {
                        bookmarks_bar = arg.trim() == "1";
                    }
                    "searchengine" => {
                        search_engine = arg.trim().to_ascii_lowercase();
                        return;
                    }
                    "overlay" => {
                        overlay = true;
                        popup_kind = PopupKind::None;
                    }
                    "dismiss" => {
                        overlay = false;
                        popup_kind = PopupKind::None;
                        if let Some(t) = tabs.get_mut(active) {
                            if t.is_settings {
                                t.is_settings = false;
                                if t.view.is_none() {
                                    t.title = "Yeni sekme".into();
                                    t.url.clear();
                                }
                            }
                        }
                    }
                    "new" => {
                        let id = next_id;
                        next_id += 1;
                        tabs.push(Tab {
                            id,
                            title: "Yeni sekme".into(),
                            url: String::new(),
                            favicon: String::new(),
                            pinned: false,
                            excluded: false,
                            loading: false,
                            load_started: None,
                            load_ms: None,
                            stats_epoch: 1,
                            is_settings: false,
                            view: None,
                        });
                        active = tabs.len() - 1;
                        overlay = false;
                        editor = false;
                        popup_kind = PopupKind::None;
                        send_js_msg(&shell, "focus");
                    }
                    "settings-tab" => {
                        if editor {
                            editor = false;
                            send_js_msg(&shell, "editor-closed");
                        }
                        popup_kind = PopupKind::None;
                        let section = arg.trim();
                        let target_url = if section.is_empty() {
                            "negative://settings".to_string()
                        } else {
                            format!("negative://settings#{section}")
                        };
                        let target_title = if section.is_empty() {
                            "Ayarlar".to_string()
                        } else {
                            section.to_string()
                        };
                        if let Some(pos) = tabs.iter().position(|t| t.url.starts_with("negative://settings")) {
                            tabs[pos].url = target_url;
                            tabs[pos].title = target_title;
                            tabs[pos].view = None;
                            tabs[pos].is_settings = true;
                            active = pos;
                        } else {
                            let id = next_id;
                            next_id += 1;
                            tabs.push(Tab {
                                id,
                                title: target_title,
                                url: target_url,
                                favicon: String::new(),
                                pinned: false,
                                excluded: false,
                                loading: false,
                                load_started: None,
                                load_ms: None,
                                stats_epoch: 1,
                                is_settings: true,
                                view: None,
                            });
                            active = tabs.len() - 1;
                        }
                        overlay = false;
                    }
                    "home" => {
                        if let Some(t) = tabs.get_mut(active) {
                            t.view = None;
                            t.url.clear();
                            t.favicon.clear();
                            t.title = "Yeni sekme".into();
                            t.loading = false;
                            t.is_settings = false;
                        }
                        overlay = false;
                        editor = false;
                        popup_kind = PopupKind::None;
                    }
                    "go" | "tabgo" => {
                        let query = if op == "tabgo" {
                            let Some((tab, q)) = arg.split_once(' ') else { return; };
                            if tab.parse::<u32>().ok() != tabs.get(active).map(|t| t.id) { return; }
                            q
                        } else {
                            arg
                        };
                        let q_trim = query.trim();
                        if q_trim.eq_ignore_ascii_case("negative://settings") || q_trim.eq_ignore_ascii_case("negative://ayarlar") {
                            if let Some(t) = tabs.get_mut(active) {
                                t.view = None;
                                t.url = "negative://settings".to_string();
                                t.title = "Ayarlar".to_string();
                                t.is_settings = true;
                            }
                            overlay = false;
                            popup_kind = PopupKind::None;
                        } else if let Some(target) = resolve_input(query, &search_engine) {
                            let host_title = Url::parse(&target)
                                .ok()
                                .and_then(|u| u.host_str().map(str::to_string))
                                .unwrap_or_else(|| target.clone());
                            let pb = page_bounds(&window, bookmarks_bar, chromeless, editor, focus_mode);
                            overlay = false;
                            popup_kind = PopupKind::None;
                            if let Some(t) = tabs.get_mut(active) {
                                t.is_settings = false;
                                t.url = target.clone();
                                t.title = host_title;
                                t.favicon = favicon_for(&target);
                                t.loading = true;
                                t.load_started = Some(Instant::now());
                                if let Some(v) = &t.view {
                                    let _ = v.load_url(&target);
                                } else if let Ok(v) = create_tab_webview(
                                    &window,
                                    &surface,
                                    &target,
                                    t.id,
                                    pb,
                                    proxy.clone(),
                                    dl_counter.clone(),
                                ) {
                                    t.view = Some(v);
                                }
                            }
                        }
                    }
                    "back" | "forward" | "reload" => {
                        if let Some(v) = tabs.get(active).and_then(|t| t.view.as_ref()) {
                            let js = match op {
                                "back" => "history.back()",
                                "forward" => "history.forward()",
                                _ => "location.reload()",
                            };
                            let _ = v.evaluate_script(js);
                        }
                    }
                    "select" => {
                        if let Some(i) = ix {
                            active = i;
                            popup_kind = PopupKind::None;
                            overlay = false;
                        }
                    }
                    "close" => {
                        let target_i = ix.unwrap_or(active);
                        if tabs.len() > 1 {
                            let removed = tabs.remove(target_i);
                            if !removed.url.is_empty() && !removed.is_settings {
                                closed.push(removed.url);
                            }
                            if active >= tabs.len() {
                                active = tabs.len() - 1;
                            }
                            overlay = tabs[active].is_settings;
                        } else if let Some(t) = tabs.get_mut(0) {
                            t.view = None;
                            t.url.clear();
                            t.favicon.clear();
                            t.title = "Yeni sekme".into();
                            t.is_settings = false;
                            overlay = false;
                        }
                        popup_kind = PopupKind::None;
                    }
                    "duplicate" => {
                        if let Some(i) = ix {
                            let url = tabs[i].url.clone();
                            if !url.is_empty() && !tabs[i].is_settings {
                                let id = next_id;
                                next_id += 1;
                                let pb = page_bounds(&window, bookmarks_bar, chromeless, editor, focus_mode);
                                let v = create_tab_webview(&window, &surface, &url, id, pb, proxy.clone(), dl_counter.clone()).ok();
                                tabs.push(Tab {
                                    id,
                                    title: tabs[i].title.clone(),
                                    url: url.clone(),
                                    favicon: favicon_for(&url),
                                    pinned: false,
                                    excluded: false,
                                    loading: true,
                                    load_started: Some(Instant::now()),
                                    load_ms: None,
                                    stats_epoch: 1,
                                    is_settings: false,
                                    view: v,
                                });
                                active = tabs.len() - 1;
                                overlay = false;
                            }
                        }
                    }
                    "pin" => {
                        if let Some(i) = ix {
                            tabs[i].pinned = !tabs[i].pinned;
                        }
                    }
                    "exclude" => {
                        if let Some(i) = ix {
                            if let Ok(u) = Url::parse(&tabs[i].url) {
                                if let Some(h) = u.host_str().map(str::to_string) {
                                    if !excluded_hosts.remove(&h) {
                                        excluded_hosts.insert(h.clone());
                                    }
                                    for t in &mut tabs {
                                        t.excluded = Url::parse(&t.url)
                                            .ok()
                                            .and_then(|tu| tu.host_str().map(|th| excluded_hosts.contains(th)))
                                            .unwrap_or(false);
                                    }
                                }
                            }
                        }
                    }
                    "move" => {
                        if let (Some(i), Some(j_id)) = (ix, ids.next()) {
                            if let Some(j) = tabs.iter().position(|t| t.id == j_id) {
                                let cur_id = tabs[active].id;
                                let t = tabs.remove(i);
                                let dest = j.min(tabs.len());
                                tabs.insert(dest, t);
                                active = tabs.iter().position(|t| t.id == cur_id).unwrap_or(0);
                            }
                        }
                    }
                    "restore" => {
                        if let Some(url) = closed.pop() {
                            let id = next_id;
                            next_id += 1;
                            let pb = page_bounds(&window, bookmarks_bar, chromeless, editor, focus_mode);
                            let v = create_tab_webview(&window, &surface, &url, id, pb, proxy.clone(), dl_counter.clone()).ok();
                            tabs.push(Tab {
                                id,
                                title: url.clone(),
                                url: url.clone(),
                                favicon: favicon_for(&url),
                                pinned: false,
                                excluded: false,
                                loading: true,
                                load_started: Some(Instant::now()),
                                load_ms: None,
                                stats_epoch: 1,
                                is_settings: false,
                                view: v,
                            });
                            active = tabs.len() - 1;
                            overlay = false;
                        }
                    }
                    "menu-open" => {
                        popup_kind = if popup_kind == PopupKind::BrowserMenu { PopupKind::None } else { PopupKind::BrowserMenu };
                        if popup_kind != PopupKind::None { sync_popup(&shell, popup_kind); }
                    }
                    "bookmarks-more-open" => {
                        popup_kind = if popup_kind == PopupKind::BookmarksOverflow { PopupKind::None } else { PopupKind::BookmarksOverflow };
                        if popup_kind != PopupKind::None { sync_popup(&shell, popup_kind); }
                    }
                    "downloads-open" => {
                        publish_downloads(&shell, &downloads);
                        popup_kind = if popup_kind == PopupKind::Downloads { PopupKind::None } else { PopupKind::Downloads };
                        if popup_kind != PopupKind::None { sync_popup(&shell, popup_kind); }
                    }
                    "shields-open" => {
                        popup_kind = if popup_kind == PopupKind::Shields { PopupKind::None } else { PopupKind::Shields };
                        if popup_kind != PopupKind::None { sync_popup(&shell, popup_kind); }
                    }
                    "extpopup-open" => {
                        popup_kind = if popup_kind == PopupKind::Extensions { PopupKind::None } else { PopupKind::Extensions };
                        if popup_kind != PopupKind::None { sync_popup(&shell, popup_kind); }
                    }
                    "stats-open" => {
                        popup_kind = if popup_kind == PopupKind::Statistics { PopupKind::None } else { PopupKind::Statistics };
                        if popup_kind != PopupKind::None { sync_popup(&shell, popup_kind); }
                    }
                    "tab-menu-open" => {
                        let mut parts = arg.split_whitespace();
                        if let (Some(id), Some(x)) = (
                            parts.next().and_then(|v| v.parse::<u32>().ok()),
                            parts.next().and_then(|v| v.parse::<u32>().ok()),
                        ) {
                            popup_kind = PopupKind::TabMenu { id, x };
                            sync_popup(&shell, popup_kind);
                        }
                    }
                    "extpopup-close" | "extpopup-cancel" => {
                        popup_kind = PopupKind::None;
                    }
                    "extpopup-ready" => {
                        sync_popup(&shell, popup_kind);
                    }
                    "menu-state" | "downloads-state" | "shields-state" | "stats-state" | "extpopup-state" | "tab-menu-state" => {
                        if let Some(pv) = &popup {
                            send_js_msg(pv, &format!("{op} {arg}"));
                        }
                        return;
                    }
                    "menu-item" => {
                        popup_kind = PopupKind::None;
                        send_js_msg(&shell, &format!("menu-select:{arg}"));
                    }
                    "tab-menu-item" => {
                        popup_kind = PopupKind::None;
                        if let Some((target, act)) = arg.split_once(' ') {
                            let _ = proxy.send_event(UserEvent::ShellIpc(format!("{act} {target}")));
                        }
                    }
                    "downloads-all" => {
                        popup_kind = PopupKind::None;
                        send_js_msg(&shell, "show-downloads");
                    }
                    "dl-open" | "dl-reveal" => {
                        if let Ok(dl_id) = arg.trim().parse::<u64>() {
                            if let Some(d) = downloads.iter().find(|d| d.id == dl_id) {
                                open_external(&d.path, op == "dl-reveal");
                            }
                        }
                    }
                    "extpopup-manage" => {
                        popup_kind = PopupKind::None;
                        send_js_msg(&shell, "extpopup-manage");
                    }
                    "extpopup-pin" => {
                        send_js_msg(&shell, &format!("extpopup-pin:{arg}"));
                    }
                    "brave-act" => {
                        send_js_msg(&shell, &format!("brave-act:{arg}"));
                    }
                    "editor-open" => {
                        if let Some(v) = tabs.get(active).and_then(|t| t.view.as_ref()) {
                            editor = true;
                            popup_kind = PopupKind::None;
                            let _ = v.evaluate_script(visual_editor::PAGE_EDITOR_SCRIPT);
                            send_js_msg(&shell, "editor-opened");
                        } else {
                            send_js_msg(&shell, "notice:Düzenlemek için önce bir web sitesi açın.");
                        }
                    }
                    "editor-close" => {
                        editor = false;
                        if let Some(v) = tabs.get(active).and_then(|t| t.view.as_ref()) {
                            let _ = v.evaluate_script("window.__negEd&&window.__negEd.destroy();");
                        }
                        send_js_msg(&shell, "editor-closed");
                    }
                    "editor-eval" => {
                        if let Some(v) = tabs.get(active).and_then(|t| t.view.as_ref()) {
                            if let Ok(encoded) = serde_json::to_string(arg) {
                                let script = format!(
                                    "(()=>{{try{{const m=JSON.parse({encoded});if(window.__negEd)window.__negEd.exec(m.cmd,m.data);}}catch(_){{}}}})()"
                                );
                                let _ = v.evaluate_script(&script);
                            }
                        }
                        return;
                    }
                    "update-check" => {
                        spawn_update_check(proxy.clone(), arg.trim() == "manual");
                        return;
                    }
                    "update-install" => {
                        let url = if arg.trim().starts_with("http") {
                            arg.trim()
                        } else {
                            "https://github.com/sigmamen728-sudo/negative-browser/releases/latest"
                        };
                        open_external(url, false);
                        return;
                    }
                    _ => return,
                }

                layout(&window, &surface, &shell, &popup, &tabs, active, bookmarks_bar, overlay, editor, chromeless, focus_mode, popup_kind);
                refresh(&shell, &tabs, active, pages_loaded, total_load_ms, &mut last_state);
            }
            _ => {}
        }
    });
}
