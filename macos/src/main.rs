use std::path::PathBuf;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;
use url::Url;
use wry::{Rect, WebView, WebViewBuilder};

enum UserEvent {
    Ipc(String),
}

struct Tab {
    id: u32,
    title: String,
    url: String,
    view: Option<WebView>,
}

fn prefs_path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    let dir = home.join("Library").join("Application Support").join("NEGATIVE");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("prefs.json")
}

fn resolve_input(raw: &str) -> String {
    let s = raw.trim();
    if let Ok(u) = Url::parse(s) {
        if matches!(u.scheme(), "http" | "https") {
            return u.to_string();
        }
    }
    if !s.contains(' ') && s.contains('.') {
        return format!("https://{s}");
    }
    format!("https://www.google.com/search?q={}", url::form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>())
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("NEGATIVE")
        .with_inner_size(LogicalSize::new(1180.0, 780.0))
        .with_transparent(true);
    #[cfg(target_os = "macos")]
    {
        wb = wb
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true);
    }
    let window = wb.build(&event_loop).expect("failed to build window");

    #[cfg(target_os = "macos")]
    {
        let _ = window_vibrancy::apply_vibrancy(
            &window,
            window_vibrancy::NSVisualEffectMaterial::HudWindow,
            None,
            Some(14.0),
        );
    }

    let sz = window.inner_size().to_logical::<f64>(window.scale_factor());
    let shell = WebViewBuilder::new()
        .with_transparent(true)
        .with_html(include_str!("shell.html"))
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(sz.width, sz.height).into(),
        })
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        })
        .build_as_child(&window)?;

    let mut tabs = vec![Tab { id: 1, title: "Yeni sekme".into(), url: String::new(), view: None }];
    let mut active_id: u32 = 1;
    let mut next_id: u32 = 2;
    let mut overlay = false;

    let sync_ui = |shell: &WebView, tabs: &[Tab], active_id: u32| {
        let items: Vec<serde_json::Value> = tabs
            .iter()
            .map(|t| serde_json::json!({ "id": t.id, "title": t.title, "url": t.url }))
            .collect();
        let js = format!(
            "window.__updateTabs && window.__updateTabs({}, {});",
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".into()),
            active_id
        );
        let _ = shell.evaluate_script(&js);
    };

    let layout = |window: &tao::window::Window, shell: &WebView, tabs: &[Tab], active_id: u32, overlay: bool| {
        let s = window.inner_size().to_logical::<f64>(window.scale_factor());
        let top = 118.0;
        let _ = shell.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(s.width, s.height).into(),
        });
        for t in tabs {
            if let Some(v) = &t.view {
                let show = !overlay && t.id == active_id && !t.url.is_empty();
                let _ = v.set_visible(show);
                if show {
                    let _ = v.set_bounds(Rect {
                        position: LogicalPosition::new(0.0, top).into(),
                        size: LogicalSize::new(s.width, (s.height - top).max(1.0)).into(),
                    });
                }
            }
        }
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                layout(&window, &shell, &tabs, active_id, overlay);
            }
            Event::UserEvent(UserEvent::Ipc(msg)) => {
                if msg == "ready" {
                    if let Ok(saved) = std::fs::read_to_string(prefs_path()) {
                        let js = format!(
                            "window.__loadPrefs && window.__loadPrefs({});",
                            serde_json::to_string(&saved).unwrap_or_else(|_| "\"{}\"".into())
                        );
                        let _ = shell.evaluate_script(&js);
                    }
                    sync_ui(&shell, &tabs, active_id);
                } else if let Some(raw) = msg.strip_prefix("prefs:") {
                    let _ = std::fs::write(prefs_path(), raw);
                } else if let Some(flag) = msg.strip_prefix("overlay:") {
                    overlay = flag == "1";
                    layout(&window, &shell, &tabs, active_id, overlay);
                } else if msg == "new" {
                    let id = next_id;
                    next_id += 1;
                    tabs.push(Tab { id, title: "Yeni sekme".into(), url: String::new(), view: None });
                    active_id = id;
                    sync_ui(&shell, &tabs, active_id);
                    layout(&window, &shell, &tabs, active_id, overlay);
                } else if let Some(id_str) = msg.strip_prefix("select:") {
                    if let Ok(id) = id_str.parse::<u32>() {
                        if tabs.iter().any(|t| t.id == id) {
                            active_id = id;
                            sync_ui(&shell, &tabs, active_id);
                            layout(&window, &shell, &tabs, active_id, overlay);
                        }
                    }
                } else if let Some(id_str) = msg.strip_prefix("close:") {
                    if let Ok(id) = id_str.parse::<u32>() {
                        if tabs.len() > 1 {
                            tabs.retain(|t| t.id != id);
                            if active_id == id {
                                active_id = tabs[0].id;
                            }
                            sync_ui(&shell, &tabs, active_id);
                            layout(&window, &shell, &tabs, active_id, overlay);
                        }
                    }
                } else if msg == "home" {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                        t.url.clear();
                        t.title = "Yeni sekme".into();
                        t.view = None;
                    }
                    sync_ui(&shell, &tabs, active_id);
                    layout(&window, &shell, &tabs, active_id, overlay);
                } else if msg == "back" || msg == "forward" || msg == "reload" {
                    if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                        if let Some(v) = &t.view {
                            let js = match msg.as_str() {
                                "back" => "history.back()",
                                "forward" => "history.forward()",
                                _ => "location.reload()",
                            };
                            let _ = v.evaluate_script(js);
                        }
                    }
                } else if let Some(raw) = msg.strip_prefix("go:") {
                    let target = resolve_input(raw);
                    let host_title = Url::parse(&target)
                        .ok()
                        .and_then(|u| u.host_str().map(str::to_string))
                        .unwrap_or_else(|| target.clone());
                    let s = window.inner_size().to_logical::<f64>(window.scale_factor());
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                        t.url = target.clone();
                        t.title = host_title;
                        if let Some(v) = &t.view {
                            let _ = v.load_url(&target);
                        } else if let Ok(v) = WebViewBuilder::new()
                            .with_url(&target)
                            .with_bounds(Rect {
                                position: LogicalPosition::new(0.0, 118.0).into(),
                                size: LogicalSize::new(s.width, (s.height - 118.0).max(1.0)).into(),
                            })
                            .build_as_child(&window)
                        {
                            t.view = Some(v);
                        }
                    }
                    sync_ui(&shell, &tabs, active_id);
                    layout(&window, &shell, &tabs, active_id, overlay);
                }
            }
            _ => {}
        }
    });
}
