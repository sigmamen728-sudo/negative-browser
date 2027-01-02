#![windows_subsystem = "windows"]
#![allow(dead_code)]

mod compat;
mod monitor;
mod background;
mod extension_popup;
mod extension_action;
mod extension_pages;
mod extension_icons;
mod setup;
mod site_host;
mod jump_list;
mod import_data;
mod liquid_glass;
mod visual_editor;
mod crab_intro;
mod updater;
mod downloads_ui;
mod store_fetch;
mod rust_engine;
mod ui_assets;
const BRAND: &str = "NEGATIVE";
const WINDOW_TITLE: windows::core::PCWSTR = w!("NEGATIVE");
mod ultimate;
mod permissions;
mod policy;
mod ui;
mod web;
#[path = "page-speed.rs"]
mod page_speed;

use std::{
    cell::RefCell,
    collections::VecDeque,
    path::PathBuf,
    sync::mpsc::{self, Receiver, SyncSender},
    time::Instant,
};
use url::Url;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2DownloadOperation, ICoreWebView2Environment, COREWEBVIEW2_DOWNLOAD_STATE,
    COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS, COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC,
};
use windows::{
    core::{w, Error, Result},
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST, GetStockObject, HBRUSH, BLACK_BRUSH, UpdateWindow},
        System::{
            Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED},
            LibraryLoader::GetModuleHandleW,
        },
        UI::{
            Input::KeyboardAndMouse::*,
            WindowsAndMessaging::*,
        },
    },
};
use monitor::Sample;
use policy::{destination_with_engine, Saver, SearchEngine, SAMPLE_INTERVAL, SLOW_NAVIGATION};
use web::{Page, Popup};

const EVENT_MESSAGE: u32 = WM_APP + 1;
const SAMPLE_MESSAGE: u32 = WM_APP + 2;
const BACKGROUND_MESSAGE: u32 = WM_APP + 3;
const TIMER: usize = 1;
const GIB: u64 = 1 << 30;
const RAM_LIMITS: [u64; 4] = [GIB / 2, GIB, 3 * GIB / 2, 3 * GIB];

thread_local! {
    static BROWSER: RefCell<Option<Browser>> = const { RefCell::new(None) };
    static EVENTS: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}

#[derive(Clone, Copy)]
enum Action { Fullscreen, Window, Private, History, Downloads, Palette, OpenFile, TabSearch, UserKey(char), Go, New, Close, Back, Forward, Reload, Focus, Next, Previous, Stop, Saver, Keep, Limit }

enum Event {
    Action(Action),
    OpenExtension(extension_pages::Entry, String),
    AttachExtensionAction(HWND, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller),
    ShowExtensionAction(HWND, Option<(i32,i32)>),
    CloseExtensionAction(HWND),
    ExtensionActionFailed(HWND),
    ExtensionPopupFailed(String),
    ExtensionPopup(webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller),
    Chrome(webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Controller),
    Command(String),
    ShellFailure(bool,String),
    ShellEnvironment(ICoreWebView2Environment),
    ToolResult(String),
    EditorResult(String),
    WpSearchResult(String),
    WpPluginInstalled(String, String, String),
    UpdateAvailable(String),
    UpdateCheckStatus(String),
    RustPageReady(u32, String, String, String),
    MediaChecked(u32,bool),
    Environment(Result<ICoreWebView2Environment>),
    Page(u32, Result<Page>),
    Started(u32, u64, Instant),
    Finished(u32, u64, bool, Instant),
    Source(u32, bool),
    PageFocused(u32),
    Title(u32),
    PageFullscreen(u32, bool),
    PermissionAsk(u32, String, &'static str, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2PermissionRequestedEventArgs, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral),
    Blocked(u32),
    Popup(u32, Popup),
    PopupClose(u32),
    Download(u32, ICoreWebView2DownloadOperation),
    DownloadPrompt(u32, String, i64, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadStartingEventArgs, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral),
    DownloadChosen(u64, Option<String>),
    DownloadFolderPicked(String),
    DownloadUpdated(u64),
    StoreClick(u32, String, bool),
    Suspended(u32, bool),
    Failed(u32),
}

fn post(hwnd: HWND, event: Event) {
    EVENTS.with(|events| {
        let mut events = events.borrow_mut();
        let wake = events.is_empty();
        events.push_back(event);
        if wake {
            unsafe { let _ = PostMessageW(Some(hwnd), EVENT_MESSAGE, WPARAM(0), LPARAM(0)); }
        }
    });
}

fn shortcut(key: u32) -> Option<Action> {
    let down = |key: VIRTUAL_KEY| unsafe { GetKeyState(i32::from(key.0)) < 0 };
    let ctrl = down(VK_CONTROL);
    let shift = down(VK_SHIFT);
    let alt = down(VK_MENU);
    if ctrl && !alt {
        return match key {
            0x4b => Some(Action::Palette),
            0x41 if shift => Some(Action::TabSearch),
            0x4c => Some(Action::Focus),
            0x4e if shift => Some(Action::Private),
            0x4e => Some(Action::Window),
            0x4f if !shift => Some(Action::OpenFile),
            0x48 => Some(Action::History),
            0x4a => Some(Action::Downloads),
            0x54 => Some(Action::New),
            0x57 => Some(Action::Close),
            0x52 => Some(Action::Reload),
            0x09 if shift => Some(Action::Previous),
            0x09 => Some(Action::Next),
            0x21 => Some(Action::Previous),
            0x22 => Some(Action::Next),
            _ => None,
        };
    }
    if alt && !ctrl && (65..=90).contains(&key){let c=(key as u8 as char).to_ascii_lowercase();if BROWSER.with(|s|s.try_borrow().ok().and_then(|v|v.as_ref().map(|b|b.tools.keys.contains(c))).unwrap_or(false)){return Some(Action::UserKey(c));}}
    if alt {
        return match key {
            0x25 => Some(Action::Back),
            0x27 => Some(Action::Forward),
            _ => None,
        };
    }
    match key {
        0x7a => Some(Action::Fullscreen),
        0x74 => Some(Action::Reload),
        0x75 => Some(Action::Focus),
        0x1b => Some(Action::Stop),
        _ => None,
    }
}

enum Target { Url(Url), LocalFile(Url), Extension(Url), Popup(Popup), RustHtml(String) }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Sleep { Awake, Pending, Asleep }

struct Tab {
    id: u32,
    page: Option<Page>,
    target: Option<Target>,
    url: String,
    title: String,
    extension_name: Option<String>,
    notice: String,
    navigation: Option<(u64, Instant)>,
    load_ms: Option<u128>,
    stats_epoch: u64,
    same_document: bool,
    hidden: Instant,
    sleep_checked: Option<Instant>,
    sleep: Sleep,
    keep: bool,
    popup: bool,
    failed: bool,
    favicon: String,
    downloads: Vec<ICoreWebView2DownloadOperation>,
    https_fallback: Option<Url>,
}

impl Tab {
    fn new(id: u32, target: Option<Target>) -> Self {
        Self {
            id, page: None, target, url: String::new(), title: "New tab".into(), extension_name: None,
            notice: String::new(), navigation: None, load_ms: None, stats_epoch: 0, same_document:false, hidden: Instant::now(), sleep_checked: None,
            sleep: Sleep::Awake, keep: false, popup: false, failed: false, favicon: String::new(), downloads: Vec::new(), https_fallback: None,
        }
    }

    fn status(&self) -> String {
        if !self.notice.is_empty() { return self.notice.clone(); }
        if self.target.is_some() { return "Starting WebView2…".into(); }
        if self.navigation.is_some() { return "Loading…".into(); }
        match self.load_ms {
            Some(ms) if ms >= SLOW_NAVIGATION.as_millis() => format!("Slow load: {ms} ms"),
            Some(ms) => format!("Loaded in {ms} ms"),
            None if self.page.is_none() => "Ready".into(),
            None => "Page ready".into(),
        }
    }

    fn caption(&self) -> String {
        if self.sleep == Sleep::Asleep {
            format!("Sleep · {}", self.title)
        } else if self.load_ms.is_some_and(|ms| ms >= SLOW_NAVIGATION.as_millis()) {
            format!("Slow · {}", self.title)
        } else {
            self.title.clone()
        }
    }
}

struct Sampler {
    request: SyncSender<Vec<u32>>,
    reply: Receiver<Sample>,
}

struct Browser {
    ui: ui::Ui,
    profile: PathBuf,
    launch_profile: PathBuf,
    jump_identity: Option<jump_list::Identity>,
    jump_worker: Option<jump_list::Worker>,
    jump_pending: Vec<jump_list::Change>,
    env: Option<ICoreWebView2Environment>,
    env_pending: bool,
    creating: Option<u32>,
    tabs: Vec<Tab>,
    active: usize,
    next_id: u32,
    bounds: RECT,
    sampler: Option<Sampler>,
    sample: Option<Sample>,
    busy_samples: u8,
    sample_seconds: u64,
    last_sample: Instant,
    fullscreen: Option<(i32, WINDOWPLACEMENT)>,
    page_fullscreen: bool,
    https_only: bool,
    safe_browsing: bool,
    permission_prompt: Option<(u32, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2PermissionRequestedEventArgs, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral)>,
    pending_downloads: Vec<(u64, u32, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2DownloadStartingEventArgs, webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Deferral)>,
    next_dl_seq: u64,
    tools:ultimate::Tools,
    background: Option<background::Worker>,
    background_enabled: bool,
    recent_loads: std::collections::VecDeque<(String,u128)>,
    load_failures: u64,
    row_buffer: String,
    saver: Saver,
    search_engine: SearchEngine,
    engine_home: bool,
    engine_kind: rust_engine::EngineKind,
    standalone_runtime: Option<PathBuf>,
    delay:u64, overlay:bool, closed:Vec<String>, excluded:std::collections::HashSet<String>,
    limit: usize,
    tab_limit: usize,
    blocking: u8,
    lazy_images: bool,
    preconnect: bool,
    turbo_hover: bool,
    turbo_no_anim: bool,
    turbo_block_fonts: bool,
    password_autosave: bool,
    fingerprint_shield: bool,
}

impl Browser {
    unsafe fn new(ui: ui::Ui, profile: PathBuf, launch_profile: PathBuf, jump_identity: Option<jump_list::Identity>) -> Self {
        let bounds = ui.layout();
        let mut browser = Self {
            ui, profile, launch_profile, jump_identity, jump_worker: None, jump_pending: Vec::new(), env: None, env_pending: false, creating: None, tabs: Vec::new(),
            active: 0, next_id: 0, bounds, sampler: None, sample: None,
            tools:Default::default(), background:None, background_enabled:false,
            recent_loads:std::collections::VecDeque::with_capacity(12),load_failures:0,row_buffer:String::new(),
            tab_limit: 20, blocking: 3, lazy_images: false, preconnect: false, turbo_hover: false, turbo_no_anim: false, turbo_block_fonts: false, password_autosave:!private_session(),
            fingerprint_shield: true,
            saver: Saver::Balanced, search_engine: SearchEngine::Google, engine_home: false, engine_kind: rust_engine::EngineKind::Chromium, standalone_runtime: None, delay:60, overlay:false, closed:Vec::new(),excluded:Default::default(), limit: 2, busy_samples: 0, sample_seconds: 10, last_sample: Instant::now(), fullscreen: None, page_fullscreen: false, https_only: false, safe_browsing: true, permission_prompt: None, pending_downloads: Vec::new(), next_dl_seq: 0,
        };
        if cfg!(feature="clean-release") {
            let saved_rt = std::fs::read_to_string(browser.profile.join("engine.runtime")).ok().map(|s| PathBuf::from(s.trim())).filter(|p| rust_engine::is_valid_chromium_dir(p));
            browser.standalone_runtime = saved_rt.or_else(|| rust_engine::resolve_standalone_runtime(None));
            browser.env_pending=web::start_environment(browser.ui.hwnd,&browser.profile,browser.standalone_runtime.as_deref()).is_ok();
        }
        if !browser.env_pending {
            let _=ui::environment(browser.ui.hwnd,&browser.profile.join("Interface"));
        }
        browser.new_tab(None);
        browser
    }

    unsafe fn resize(&mut self) {
        self.bounds = self.ui.layout();
        if let Some(page) = self.tabs.get(self.active).and_then(|t| t.page.as_ref()) {
            page.bounds(self.bounds);
        }
        self.arrange();
        self.ui.extension_popup.reposition_statistics(self.ui.hwnd);
    }

    unsafe fn new_tab(&mut self, target: Option<Target>) {
        self.next_id += 1;
        self.tabs.push(Tab::new(self.next_id, target));
        self.select(self.tabs.len() - 1, true);
        self.start_pending();
    }

    unsafe fn new_user_tab(&mut self) {
        let target = if self.engine_home {
            Url::parse(self.search_engine.home_url()).ok().map(Target::Url)
        } else {
            None
        };
        self.new_tab(target);
    }

    unsafe fn select(&mut self, index: usize, focus: bool) {
        self.ui.close_menus();
        self.ui.extension_action.close();
        if index >= self.tabs.len() { return; }
        if self.tools.split==Some(self.tabs[index].id){self.tools.split=Some(self.tabs[self.active].id);}
        if index != self.active && self.page_fullscreen { self.set_fullscreen(false); }
        if index != self.active {
            self.overlay = false;
            if self.ui.editor {
                self.ui.editor = false;
                if let Some(p) = &self.tabs[self.active].page {
                    web::eval_editor(&p.core, self.ui.hwnd, "window.__negEd&&window.__negEd.disable();null");
                }
                self.ui.send("editor-closed");
                self.bounds = self.ui.layout();
            }
            let old = &mut self.tabs[self.active];
            old.hidden = Instant::now();
            if let Some(page) = &old.page { page.hide(); }
            self.active = index;
        }
        let tab = &mut self.tabs[index];
        if tab.sleep != Sleep::Awake {
            tab.sleep = Sleep::Awake;
        }
        if let Some(page) = &tab.page {
            self.overlay = false;
            if self.bounds.right <= self.bounds.left || self.bounds.bottom <= self.bounds.top {
                self.bounds = self.ui.layout();
            }
            page.show(self.bounds);
            if focus { let _ = page.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); }
        } else if focus {
            self.ui.focus_address();
        }
        self.refresh();
    }

    fn record_jump(&mut self, change: jump_list::Change) {
        if let Some(worker)=&self.jump_worker { worker.send(change); }
        else if self.jump_identity.is_some() && self.jump_pending.len()<8 { self.jump_pending.push(change); }
    }

    fn configure_jump_list(&mut self, history: bool, locale: String) {
        if let Some(identity)=self.jump_identity.take() {
            self.jump_worker=jump_list::Worker::start(identity).ok();
        }
        if let Some(worker)=&self.jump_worker {
            worker.send(jump_list::Change::Configure { history, locale });
            for change in self.jump_pending.drain(..) { worker.send(change); }
        }
    }

    unsafe fn close(&mut self, index: usize) {
        if self.tools.locks.contains(&self.tabs[index].id){return;}
        permissions::clear_tab(self.tabs[index].id);
        if self.permission_prompt.as_ref().is_some_and(|(id,_,_)| *id==self.tabs[index].id){
            self.answer_permission(permissions::state(permissions::Choice::Deny));
            self.ui.send("permission-answered");
        }
        if self.tools.split==Some(self.tabs[index].id){self.tools.split=None;}
        let was_active = index == self.active;
        if was_active && self.ui.editor {
            self.ui.editor = false;
            self.ui.send("editor-closed");
            self.bounds = self.ui.layout();
        }
        if !self.tabs[index].url.is_empty() && !self.tabs[index].url.starts_with("negative://") {
            if self.closed.len()>=32{self.closed.remove(0);}
            self.closed.push(self.tabs[index].url.clone());
        }
        let closed=self.tabs.remove(index);
        if closed.load_ms.is_some() || closed.same_document {
            if self.jump_worker.is_some()||self.jump_identity.is_some() {
                if let Some(entry)=jump_list::Entry::new(&closed.url,&closed.title) {
                    self.record_jump(jump_list::Change::Closed(entry));
                }
            }
        }
        if self.tabs.is_empty() {
            self.active = 0;
            self.new_tab(None);
        } else if was_active {
            self.active = index.min(self.tabs.len() - 1);
            self.select(self.active, !self.overlay);
        } else {
            if index < self.active { self.active -= 1; }
        }
        self.refresh();
    }

    unsafe fn go(&mut self, url: Url) {
        self.overlay = false;
        self.ui.close_menus();
        self.ui.extension_action.close();
        let mut url = url;
        let tab = &mut self.tabs[self.active];
        tab.https_fallback = None;
        // HTTPS-Only: typed http addresses try the encrypted site first and fall back if it is missing
        if self.https_only && url.scheme() == "http" && !is_local_host(&url) {
            let original = url.clone();
            let _ = url.set_scheme("https");
            tab.https_fallback = Some(original);
        }
        tab.notice.clear();
        tab.stats_epoch += 1;
        tab.load_ms = None;
        tab.same_document = false;
        tab.url = url.to_string();
        if tab.failed {
            tab.page = None;
            tab.failed = false;
            tab.downloads.clear();
        }
        if self.engine_kind == rust_engine::EngineKind::PureRust && policy::web_url(&url) {
            tab.title = url.host_str().unwrap_or("Yükleniyor").to_owned();
            rust_engine::spawn_fetch(self.ui.hwnd, tab.id, url);
            self.refresh();
            return;
        }
        if let Some(page) = &tab.page {
            match page.navigate(&url) {
                Ok(()) => { let _ = page.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC); }
                Err(error) => tab.notice = format!("Navigation failed ({:#x})", error.code().0),
            }
        } else {
            tab.target = Some(Target::Url(url));
            self.start_pending();
        }
        self.refresh();
    }

    unsafe fn start_pending(&mut self) {
        if self.creating.is_some() || self.env_pending { return; }
        loop {
            let next = self.tabs.iter().enumerate()
                .filter(|(_, tab)| tab.page.is_none() && tab.target.is_some())
                .min_by_key(|(index, _)| *index != self.active)
                .map(|(index, _)| index);
            let Some(index) = next else { break };
            if let Some(env) = &self.env {
                let id = self.tabs[index].id;
                let extension = match &self.tabs[index].target {
                    Some(Target::Extension(url)) => url.host_str().map(str::to_owned),
                    _ => None,
                };
                match web::start_page(env, self.ui.hwnd, id, extension) {
                    Ok(()) => { self.creating = Some(id); break; }
                    Err(error) => self.fail_start(index, error),
                }
            } else {
                match web::start_environment(self.ui.hwnd, &self.profile, self.standalone_runtime.as_deref()) {
                    Ok(()) => self.env_pending = true,
                    Err(error) => self.environment_failed(error),
                }
                break;
            }
        }
    }

    fn fail_start(&mut self, index: usize, error: Error) {
        let tab = &mut self.tabs[index];
        tab.target = None;
        tab.notice = format!("WebView2 could not start ({:#x})", error.code().0);
    }

    fn environment_failed(&mut self, error: Error) {
        for tab in &mut self.tabs {
            if tab.target.take().is_some() {
                tab.notice = format!("Check the WebView2 Runtime ({:#x})", error.code().0);
            }
        }
    }

    unsafe fn setup_sampler(&mut self) {
        if self.sampler.is_some() { return; }
        let hwnd = self.ui.hwnd.0 as usize;
        let (send, reply) = mpsc::sync_channel(1);
        let request = monitor::spawn(move |reading| {
            if send.try_send(reading).is_ok() {
                let hwnd = HWND(hwnd as *mut _);
                let _ = PostMessageW(Some(hwnd), SAMPLE_MESSAGE, WPARAM(0), LPARAM(0));
            }
        });
        self.sampler = Some(Sampler { request, reply });
        SetTimer(Some(self.ui.hwnd), TIMER, SAMPLE_INTERVAL.as_millis() as u32, None);
        self.sample_memory();
    }

    unsafe fn sample_memory(&mut self) {
        if let Some(sampler) = &self.sampler {
            let shell=if self.ui.shared {None}else{self.ui.env.as_ref()};
            let ids = [self.env.as_ref(), shell].into_iter().flatten()
                .filter_map(|env| web::process_ids(env).ok()).flatten().collect();
            if sampler.request.try_send(ids).is_ok(){self.last_sample=Instant::now();}
        }
    }

    unsafe fn fullscreen(&mut self) {
        let on = self.fullscreen.is_none();
        self.set_fullscreen(on);
    }

    unsafe fn page_fullscreen(&mut self, id: u32, on: bool) {
        if !on {
            // Only leave when the page, not F11, asked for fullscreen
            if self.page_fullscreen { self.set_fullscreen(false); }
            return;
        }
        if self.tabs[self.active].id != id { return; }
        self.page_fullscreen = true;
        self.set_fullscreen(true);
    }

    unsafe fn set_fullscreen(&mut self, on: bool) {
        let hwnd = self.ui.hwnd;
        if !on {
            if let Some((style, placement)) = self.fullscreen.take() {
                self.ui.chromeless = false;
                SetWindowLongW(hwnd, GWL_STYLE, style);
                let _ = SetWindowPlacement(hwnd, &placement);
                let _ = SetWindowPos(hwnd,Some(HWND_NOTOPMOST),0,0,0,0,SWP_FRAMECHANGED|SWP_NOMOVE|SWP_NOSIZE);
            }
            self.page_fullscreen = false;
            self.resize();
            return;
        }
        self.ui.close_menus();
        if self.fullscreen.is_none() {
            let style = GetWindowLongW(hwnd, GWL_STYLE);
            let mut placement = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            if GetWindowPlacement(hwnd, &mut placement).is_ok()
                && GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info).as_bool() {
                self.fullscreen = Some((style, placement));
                SetWindowLongW(hwnd, GWL_STYLE, style & !((WS_OVERLAPPEDWINDOW | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 as i32));
                let r = info.rcMonitor;
                let _ = SetWindowPos(hwnd,Some(HWND_TOPMOST),r.left,r.top,r.right-r.left,r.bottom-r.top,SWP_FRAMECHANGED);
            }
        }
        if !self.ui.chromeless { self.ui.chromeless = true; self.resize(); }
        if let Some(page) = &self.tabs[self.active].page {
            let _ = page.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
    }

    unsafe fn tick(&mut self) {
        if self.last_sample.elapsed().as_secs()>=self.sample_seconds.saturating_sub(1){
            self.sample_memory();
        }
        self.enforce_tab_limit();
        if self.delay==0 || self.saver==Saver::Off { return; }
        let pressure=self.memory_pressure();
        let delay=match self.saver {
            Saver::Aggressive=>self.delay.min(30),
            Saver::Balanced if pressure||self.busy_samples>=2=>self.delay.min(60),
            Saver::Balanced=>self.delay,
            Saver::Capacity if pressure=>self.delay.min(90),
            _=>return,
        };
        self.sleep_background(std::time::Duration::from_secs(delay),pressure&&self.saver==Saver::Capacity);
    }

    fn enforce_tab_limit(&mut self) {
        if self.tab_limit == 0 || self.tabs.len() <= self.tab_limit { return; }
        let awake = self.tabs.iter().filter(|tab| tab.sleep == Sleep::Awake).count();
        for _ in 0..awake.saturating_sub(self.tab_limit).min(3) {
            let candidate = self.tabs.iter().enumerate()
                .filter(|(index, tab)| *index != self.active && self.tools.split != Some(tab.id)
                    && !tab.keep && !tab.failed && !tab.popup && tab.sleep == Sleep::Awake
                    && tab.navigation.is_none() && tab.hidden.elapsed().as_secs() >= 5
                    && tab.sleep_checked.is_none_or(|last| last.elapsed().as_secs() >= 30)
                    && tab.page.is_some() && !tab.downloads.iter().any(download_in_progress)
                    && !is_excluded(&self.excluded, &tab.url))
                .min_by_key(|(_, tab)| tab.hidden).map(|(index, _)| index);
            let Some(index) = candidate else { break };
            let tab = &mut self.tabs[index];
            tab.sleep_checked = Some(Instant::now());
            if tab.page.as_ref().is_some_and(|page| page.check_media(self.ui.hwnd, tab.id)) {
                tab.sleep = Sleep::Pending;
            }
        }
    }

    unsafe fn sleep_background(&mut self, delay: std::time::Duration, all: bool) {
        for (index, tab) in self.tabs.iter_mut().enumerate() {
            if self.tools.split==Some(tab.id)||index == self.active || tab.keep || tab.failed || tab.hidden.elapsed() < delay
                || tab.navigation.is_some() || tab.sleep != Sleep::Awake
                || (!all && tab.sleep_checked.is_some_and(|last| last.elapsed().as_secs() < 30))
            {
                continue;
            }
            tab.downloads.retain(download_in_progress);
            if tab.downloads.is_empty() && !is_excluded(&self.excluded,&tab.url) && tab.page.as_ref().is_some_and(|page| page.check_media(self.ui.hwnd, tab.id)) {
                tab.sleep_checked = Some(Instant::now());
                tab.sleep = Sleep::Pending;
                if !all { break; }
            }
        }
    }

    unsafe fn read_sample(&mut self) {
        if let Some(sampler) = &self.sampler {
            if let Ok(value) = sampler.reply.try_recv() {
                self.busy_samples = if value.cpu_percent.is_some_and(|cpu| cpu >= 10.0) {
                    self.busy_samples.saturating_add(1)
                } else {
                    0
                };
                self.sample=Some(value);
                self.publish_memory();
            }
        }
    }

    unsafe fn publish_memory(&self) {
        let Some(sample)=self.sample else{return};
        let cpu=sample.cpu_percent.map(|v|format!("{v:.2}")).unwrap_or_default();
        self.ui.send(&format!("memory:{}|{}|{}|{}",
            (sample.working_set+524288)/1048576,cpu,sample.process_count,u8::from(sample.private_only)));
        if self.ui.statistics_open() { self.ui.sync_popup(); }
    }

    unsafe fn publish_tool_result(&self, value: &str) {
        if let Some(list)=value.strip_prefix("extlist:"){
            let ids=form_store_ids(list);
            for tab in &self.tabs {
                if ultimate::store_id(&tab.url).is_some(){
                    if let Some(page)=&tab.page {page.set_store_extensions(&ids);}
                }
            }
        }
        self.ui.send(value);
    }

    unsafe fn read_background(&mut self) {
        if let Some(worker)=&self.background {
            while let Ok(value)=worker.results.try_recv(){self.publish_tool_result(&value);}
        }
    }

    unsafe fn show_home(&mut self) {
        self.ui.close_menus();
        let current=&self.tabs[self.active];
        if current.page.is_none()&&current.target.is_none(){self.ui.focus_address();return;}
        let was_pinned=current.keep;
        let locked=self.tools.locks.remove(&current.id);
        self.next_id+=1;
        let mut home=Tab::new(self.next_id,None);
        home.keep=was_pinned;
        if locked{self.tools.locks.insert(home.id);}
        self.tabs[self.active]=home;
        self.select(self.active,true);
        self.start_pending();
    }

    unsafe fn open_local_file(&mut self) {
        use windows::Win32::UI::Controls::Dialogs::*;
        use windows::core::{PCWSTR,PWSTR};
        let mut buffer=vec![0u16;32768];
        let filter:Vec<u16>=concat!(
            "Görüntülenebilir dosyalar\0*.html;*.htm;*.pdf;*.txt;*.json;*.xml;*.png;*.jpg;*.jpeg;*.gif;*.webp;*.bmp;*.ico;*.svg;*.avif;*.mp3;*.wav;*.ogg;*.m4a;*.flac;*.mp4;*.webm;*.ogv\0",
            "HTML ve belgeler\0*.html;*.htm;*.pdf;*.txt;*.json;*.xml\0",
            "Görseller\0*.png;*.jpg;*.jpeg;*.gif;*.webp;*.bmp;*.ico;*.svg;*.avif\0",
            "Ses ve video\0*.mp3;*.wav;*.ogg;*.m4a;*.flac;*.mp4;*.webm;*.ogv\0\0"
        ).encode_utf16().collect();
        let mut dialog=OPENFILENAMEW{
            lStructSize:size_of::<OPENFILENAMEW>() as u32,
            hwndOwner:self.ui.hwnd,lpstrFilter:PCWSTR(filter.as_ptr()),lpstrFile:PWSTR(buffer.as_mut_ptr()),
            nMaxFile:buffer.len() as u32,
            Flags:OFN_FILEMUSTEXIST|OFN_PATHMUSTEXIST|OFN_NOCHANGEDIR|OFN_EXPLORER,
            ..Default::default()
        };
        if GetOpenFileNameW(&mut dialog).as_bool(){
            use std::os::windows::ffi::OsStringExt;
            let end=buffer.iter().position(|&unit|unit==0).unwrap_or(buffer.len());
            let path=PathBuf::from(std::ffi::OsString::from_wide(&buffer[..end]));
            let extension=path.extension().and_then(|ext|ext.to_str()).map(str::to_ascii_lowercase);
            let supported=matches!(extension.as_deref(),Some(
                "html"|"htm"|"pdf"|"txt"|"json"|"xml"|
                "png"|"jpg"|"jpeg"|"gif"|"webp"|"bmp"|"ico"|"svg"|"avif"|
                "mp3"|"wav"|"ogg"|"m4a"|"flac"|"mp4"|"webm"|"ogv"
            ));
            if supported {
                if let Ok(url)=Url::from_file_path(path) {
                    if url.host_str().is_none(){self.new_tab(Some(Target::LocalFile(url)));return;}
                }
            }
            self.ui.send("notice:Bu yerel dosya biçimi açılamıyor.");
        }
    }

    unsafe fn action(&mut self, action: Action) {
        match action {
            Action::Palette=>self.ui.send("palette"), Action::UserKey(c)=>self.ui.send(&format!("userkey:{c}")),
            Action::Stop if self.ui.close_menus()=>{},
            Action::Stop if self.ui.extension_action.is_open()=>self.ui.extension_action.close(),
            Action::Go => (),
            Action::OpenFile => self.open_local_file(),
            Action::TabSearch => self.ui.send("tab-search"),
            Action::New => self.new_user_tab(),
            Action::Close => self.close(self.active),
            Action::Focus => self.ui.focus_address(),
            Action::Next => self.select((self.active + 1) % self.tabs.len(), true),
            Action::Previous => self.select((self.active + self.tabs.len() - 1) % self.tabs.len(), true),
            Action::Fullscreen => self.fullscreen(),
            Action::Window => {self.extra("window","");}
            Action::Private => {self.extra("window","private");}
            Action::History => self.ui.send("show-history"),
            Action::Downloads => self.ui.send("show-downloads"),
            Action::Saver => {
                self.saver = self.saver.next();
                if self.saver == Saver::Off {
                    for tab in self.tabs.iter_mut() {
                        if tab.sleep == Sleep::Awake { continue; }
                        if let Some(page) = &tab.page { page.resume(); }
                        if tab.sleep != Sleep::Awake {
                            tab.sleep = Sleep::Awake;
                        }
                    }
                }
            }
            Action::Keep => {
                let tab = &mut self.tabs[self.active];
                tab.keep = !tab.keep;
            }
            Action::Limit => {
                self.limit = (self.limit + 1) % RAM_LIMITS.len();
            }
            _ => {
                let tab = &mut self.tabs[self.active];
                if matches!(action, Action::Reload) && (tab.failed || tab.page.is_none()) && !tab.url.starts_with("negative://") {
                    if let Ok(url) = Url::parse(&tab.url) {
                        self.go(url);
                    }
                } else if let Some(page) = &tab.page {
                    let result = match action {
                        Action::Back => page.core.GoBack(),
                        Action::Forward => page.core.GoForward(),
                        Action::Reload => page.core.Reload(),
                        Action::Stop => page.core.Stop(),
                        _ => Ok(()),
                    };
                    if let Err(error) = result {
                        tab.notice = format!("Command unavailable ({:#x})", error.code().0);
                    }
                }
            }
        }
        self.refresh();
    }

    unsafe fn event(&mut self, event: Event) {
        match event {
            Event::ShellFailure(shared,message)=>{
                if shared{
                    self.ui.shared=false;self.ui.env=None;
                    let _=ui::environment(self.ui.hwnd,&self.profile.join("Interface"));
                }else{
                    let body:Vec<_>=message.encode_utf16().chain(Some(0)).collect();
                    MessageBoxW(Some(self.ui.hwnd),windows::core::PCWSTR(body.as_ptr()),WINDOW_TITLE,MB_OK|MB_ICONERROR);
                }
            }
            Event::ShellEnvironment(env)=>{self.ui.env=Some(env);self.setup_sampler();},
            Event::OpenExtension(entry, name) => {
                self.ui.extension_popup.close();
                let url=entry.url;
                if entry.popup {
                    if let Some(env)=&self.env {
                        if let Err(error)=self.ui.extension_action.open(self.ui.hwnd,env,url,&name) {
                            self.ui.send(&format!("notice:Eklenti penceresi açılamadı. {error}"));
                        }
                    }
                } else if let Some(index)=self.tabs.iter().position(|tab|tab.url==url.as_str()) {
                    self.select(index,true);
                } else {
                    let address=url.to_string();
                    self.new_tab(Some(Target::Extension(url)));
                    self.tabs[self.active].title=name.clone();
                    self.tabs[self.active].extension_name=Some(name);
                    self.tabs[self.active].url=address;
                }
            }
            Event::AttachExtensionAction(window, controller)=>self.ui.extension_action.attach(window,controller),
            Event::ShowExtensionAction(window,height)=>self.ui.extension_action.show(self.ui.hwnd,window,height),
            Event::CloseExtensionAction(window)=>{
                if self.ui.extension_action.is_current(window){self.ui.extension_action.close();}
            }
            Event::ExtensionActionFailed(window)=>{
                if self.ui.extension_action.is_current(window) {
                    self.ui.extension_action.close();
                    self.ui.send("notice:Eklentinin açılır penceresi yüklenemedi.");
                }
            }
            Event::ExtensionPopupFailed(message)=>{
                self.ui.extension_popup.reset();
                self.ui.send(&format!("notice:{message}"));
            }
            Event::ExtensionPopup(controller)=>self.ui.extension_popup.attach(controller),
            Event::ToolResult(msg)=>self.publish_tool_result(&msg),
            Event::EditorResult(raw)=>self.ui.send(&format!("editor-state:{raw}")),
            Event::WpSearchResult(raw)=>self.ui.send(&format!("wp-search-res:{raw}")),
            Event::UpdateAvailable(raw)=>self.ui.send(&format!("update-available:{raw}")),
            Event::UpdateCheckStatus(st)=>self.ui.send(&format!("update-status:{st}")),
            Event::RustPageReady(id, url, title, html)=>{
                if let Some(index)=self.tabs.iter().position(|t|t.id==id){
                    let tab=&mut self.tabs[index];
                    tab.url=url;
                    tab.title=title;
                    if let Some(page)=&tab.page{
                        let _=page.render_html(&html);
                        if index==self.active{page.show(self.bounds);}
                    }else{
                        tab.target=Some(Target::RustHtml(html));
                        self.start_pending();
                    }
                    self.refresh();
                }
            },
            Event::WpPluginInstalled(name,css,js)=>{
                if let Some(p)=&self.tabs[self.active].page{
                    let payload=visual_editor::build_inject_payload(&css,&js);
                    let script=format!("(()=>{{try{{return window.__negEd?JSON.stringify(window.__negEd.exec('inject-plugin',{payload})):null;}}catch{{return null;}}}})()");
                    web::eval_editor(&p.core,self.ui.hwnd,&script);
                }
                self.ui.send(&format!("notice:{name} WordPress eklentisi bu sayfaya (yerel) eklendi."));
            }
            Event::Chrome(c)=>{self.ui.shell=Some(c);self.ui.capture_shell_hwnd();self.bounds=self.ui.layout();self.ui.last.clear();self.setup_sampler();self.publish_memory();}
            Event::MediaChecked(id,safe)=>{if let Some((i,t))=self.tabs.iter_mut().enumerate().find(|(_,t)|t.id==id){if t.sleep!=Sleep::Pending||!safe||t.downloads.iter().any(download_in_progress)||self.tools.split==Some(id)||i==self.active||t.keep||t.navigation.is_some()||is_excluded(&self.excluded,&t.url)||!t.page.as_ref().is_some_and(|p|p.suspend(self.ui.hwnd,id)){t.sleep=Sleep::Awake;}}}
            Event::Command(cmd)=>{let (op,arg)=cmd.split_once(' ').unwrap_or((&cmd,""));let mut ids=arg.split_whitespace().filter_map(|v|v.parse::<u32>().ok());let ix=ids.next().and_then(|id|self.tabs.iter().position(|t|t.id==id));
            if self.extra(op,arg){self.refresh();return;}
            match op{
            "ready"=>{self.ui.last.clear();self.publish_memory();updater::spawn_check(self.ui.hwnd,false);},"go"=>if let Ok(url)=destination_with_engine(arg,self.search_engine){self.go(url)},
            "searchengine"=>{self.search_engine=SearchEngine::from_str(arg);},
            "enginehome"=>{self.engine_home=arg=="1";},
            "engine"=>{
                let kind=rust_engine::EngineKind::from_str(arg);
                self.engine_kind=kind;
                for page in self.tabs.iter().filter_map(|t|t.page.as_ref()) {
                    page.set_engine_identity(kind);
                }
                let rt_info=self.standalone_runtime.as_ref().map(|p|p.to_string_lossy().into_owned()).unwrap_or_default();
                self.ui.send(&format!("engine-status:{}\t{}",kind.as_str(),rt_info));
            },
            "engine-set-dir"=>{
                let p=PathBuf::from(arg.trim().trim_matches('"'));
                if rust_engine::is_valid_chromium_dir(&p){
                    let _=std::fs::create_dir_all(&self.profile);
                    let _=std::fs::write(self.profile.join("engine.runtime"),p.to_string_lossy().as_bytes());
                    self.standalone_runtime=Some(p.clone());
                    self.ui.send(&format!("engine-status:{}\t{}",self.engine_kind.as_str(),p.to_string_lossy()));
                    self.ui.send("notice:Bağımsız Chromium motor klasörü kaydedildi. Yeniden başlatınca aktif olur.");
                }else{
                    self.ui.send("notice:Geçerli Chromium çalışma klasörü bulunamadı (msedgewebview2.exe / chrome.exe gerekli).");
                }
            },
            "dl-confirm"=>{
                if let Some((seq_s, path)) = arg.split_once(' ') {
                    if let Ok(seq) = seq_s.parse::<u64>() {
                        self.overlay = false;
                        post(self.ui.hwnd, Event::DownloadChosen(seq, Some(path.trim().to_owned())));
                    }
                }
            },
            "dl-cancel"=>{
                if let Ok(seq) = arg.trim().parse::<u64>() {
                    self.overlay = false;
                    post(self.ui.hwnd, Event::DownloadChosen(seq, None));
                }
            },
            "dl-pick-folder"=>{
                downloads_ui::spawn_folder_picker(self.ui.hwnd);
            },
            "update-check"=>updater::spawn_check(self.ui.hwnd,arg.trim()=="manual"),
            "update-install"=>updater::spawn_download_and_install(self.ui.hwnd,arg.trim().to_owned()),
            "new"=>self.new_user_tab(),"back"=>self.action(Action::Back),"forward"=>self.action(Action::Forward),"reload"=>self.action(Action::Reload),
            "settings-tab"=>{
                if self.ui.editor {
                    self.ui.editor=false;
                    self.ui.send("editor-closed");
                    self.resize();
                }
                let section=arg.trim();
                let target_url=if section.is_empty(){"negative://settings".to_owned()}else{format!("negative://settings#{section}")};
                let target_title=if section.is_empty(){"Ayarlar".to_owned()}else{section.to_owned()};
                if let Some(pos)=self.tabs.iter().position(|t|t.url.starts_with("negative://settings")){
                    self.tabs[pos].url=target_url;
                    self.tabs[pos].title=target_title;
                    self.select(pos,true);
                }else{
                    self.new_tab(None);
                    let idx=self.active;
                    self.tabs[idx].url=target_url;
                    self.tabs[idx].title=target_title;
                }
                self.overlay=false;
            },
            "fullscreen"=>self.fullscreen(),
            "sleepnow"=>self.sleep_background(std::time::Duration::ZERO, true),
            "bookmarks"=>{self.ui.bookmarks=arg=="1";self.resize();},
            "sidebar"=>{self.ui.sidebar=arg=="1";self.resize();},
            "layout"=>{let m=ui::UiLayout::from_str(arg);self.ui.layout_mode=m;self.ui.extension_popup.top_offset=m.popup_top();self.resize();},
            "ramlimit"=>if let Ok(value)=arg.parse::<usize>(){if value<RAM_LIMITS.len(){self.limit=value;}},
            "powermode"=>{
                let next=match arg{"memory"=>Saver::Aggressive,"speed"=>Saver::Off,"capacity"=>Saver::Capacity,_=>Saver::Balanced};
                if next==Saver::Off&&self.saver!=Saver::Off {
                    for tab in &mut self.tabs{
                        if tab.sleep!=Sleep::Awake{wake(tab);}
                    }
                }
                self.saver=next;
            },
            "sampleperiod"=>if let Ok(seconds @ (10|30|60))=arg.parse(){self.sample_seconds=seconds;},
            "tablimit"=>if let Ok(limit @ (0|5|10|20|30|50))=arg.parse(){self.tab_limit=limit;},
            "speedoptions"=>{
                let (blocking,lazy,preconnect)={
                    let mut fields=arg.split_whitespace();
                    (fields.next().and_then(|value|value.parse::<u8>().ok()).unwrap_or(0)&3,
                     fields.next()==Some("1"),fields.next()==Some("1"))
                };
                if blocking != self.blocking || lazy != self.lazy_images {
                    for page in self.tabs.iter().filter_map(|tab| tab.page.as_ref()) {
                        page.set_speed_options(blocking, lazy);
                    }
                }
                self.blocking=blocking;
                self.lazy_images=lazy;
                self.preconnect=preconnect;
            },
            "turbo"=>{
                let mut f=arg.split_whitespace();
                let on=f.next()==Some("1");
                let high_cpu=f.next()==Some("1");
                let hover=on && f.next()==Some("1");
                let no_anim=on && f.next()==Some("1");
                let block_fonts=on && f.next()==Some("1");
                self.turbo_hover=hover;
                self.turbo_no_anim=no_anim;
                self.turbo_block_fonts=block_fonts;
                {
                    use windows::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, ABOVE_NORMAL_PRIORITY_CLASS, HIGH_PRIORITY_CLASS};
                    let prio = if on && high_cpu { HIGH_PRIORITY_CLASS } else { ABOVE_NORMAL_PRIORITY_CLASS };
                    let _ = SetPriorityClass(GetCurrentProcess(), prio);
                }
                for page in self.tabs.iter().filter_map(|tab| tab.page.as_ref()) {
                    page.set_turbo_options(hover, no_anim, block_fonts);
                }
            },
            "preconnect"=>{
                let tab=&self.tabs[self.active];
                let (id,value)=arg.split_once(' ').unwrap_or_default();
                if id.parse::<u32>().ok()==Some(tab.id) && self.preconnect && !private_session() && tab.navigation.is_none()
                    && tab.sleep==Sleep::Awake {
                    if let (Some(page),Some(origin))=(&tab.page,page_speed::typed_origin(value)) {
                        page.preconnect(&origin);
                    }
                }
            },
            "samplememory"=>{self.publish_memory();self.sample_memory();},
            "background"=> {
                self.background_enabled=arg=="1";
                if self.background_enabled&&self.background.is_none(){
                    match background::Worker::start(self.profile.clone(),self.ui.hwnd){
                        Ok(worker)=>self.background=Some(worker),
                        Err(error)=>{
                            self.background_enabled=false;
                            self.ui.send(&format!("notice:Arka plan işçisi başlatılamadı. {error}"));
                        }
                    }
                }
            }
            "delay"=>if let Ok(n @ (0|30|60|180|300|600))=arg.parse(){self.delay=n;},
            "overlay"=>{self.overlay=true;},"dismiss"=>{self.overlay=false;if let Some(p)=&self.tabs[self.active].page{p.show(self.bounds);}},
            "editor-open"=>{
                if self.tabs[self.active].page.is_some(){
                    self.overlay=false;
                    self.ui.editor=true;
                    self.resize();
                    if let Some(p)=&self.tabs[self.active].page{
                        p.show(self.bounds);
                        web::eval_editor(&p.core,self.ui.hwnd,crate::visual_editor::PAGE_EDITOR_SCRIPT);
                        web::eval_editor(&p.core,self.ui.hwnd,"window.__negEd?JSON.stringify(window.__negEd.forceState()):null");
                    }
                    self.ui.send("editor-opened");
                }
            },
            "editor-close"=>{
                if self.ui.editor{
                    self.ui.editor=false;
                    if let Some(p)=&self.tabs[self.active].page{
                        web::eval_editor(&p.core,self.ui.hwnd,"window.__negEd&&window.__negEd.disable();null");
                    }
                    self.resize();
                    self.ui.send("editor-closed");
                }
            },
            "editor-poll"=>{
                if self.ui.editor{
                    if let Some(p)=self.tabs.get(self.active).and_then(|t|t.page.as_ref()){
                        web::eval_editor(&p.core,self.ui.hwnd,"window.__negEd?JSON.stringify(window.__negEd.poll()):null");
                    }
                }
            },
            "editor-eval"=>{
                if self.ui.editor && arg.len() <= 65_536 {
                    if let Some(p)=self.tabs.get(self.active).and_then(|t|t.page.as_ref()){
                        let safe_json = downloads_ui::json_escape(arg);
                        let script=format!("(()=>{{try{{const m=JSON.parse({safe_json});if(!m||typeof m.cmd!=='string')return null;return window.__negEd?JSON.stringify(window.__negEd.exec(m.cmd,m.arg)):null;}}catch{{return null;}}}})()");
                        web::eval_editor(&p.core,self.ui.hwnd,&script);
                    }
                }
            },
            "wp-search"=>{
                visual_editor::spawn_wp_search(self.ui.hwnd,arg.trim().to_owned());
            },
            "wp-install"=>{
                if let Some((slug,rest))=arg.split_once('\t'){
                    if let Some((name,url))=rest.split_once('\t'){
                        visual_editor::spawn_wp_install(self.ui.hwnd,self.profile.clone(),slug.to_owned(),name.to_owned(),url.to_owned());
                    }
                }
            },
            "restore"=>if let Some(url)=self.closed.pop(){self.new_tab(None);if let Ok(u)=destination_with_engine(&url,self.search_engine){self.go(u)}},
            _=>if let Some(i)=ix{match op{
            "move"=>if let Some(j)=ids.next().and_then(|id|self.tabs.iter().position(|t|t.id==id)){if let Some(current)=self.tabs.get(self.active).map(|t|t.id){let t=self.tabs.remove(i);let dest=j.min(self.tabs.len());self.tabs.insert(dest,t);self.active=self.tabs.iter().position(|t|t.id==current).unwrap_or(0);}},
            "select"=>self.select(i,true),"close"=>self.close(i),"duplicate"=>{let url=self.tabs[i].url.clone();self.new_tab(None);if let Ok(u)=destination_with_engine(&url,self.search_engine){self.go(u)}},
            "pin"=>{self.tabs[i].keep=!self.tabs[i].keep;if self.tabs[i].keep{wake(&mut self.tabs[i]);}},
            "exclude"=>if let Some(h)=hostname(&self.tabs[i].url){if !self.excluded.remove(&h){self.excluded.insert(h);for t in &mut self.tabs{if is_excluded(&self.excluded,&t.url){wake(t);}}}},
            "wake"=>wake(&mut self.tabs[i]),"sleep"=>{let t=&mut self.tabs[i];if self.tools.split!=Some(t.id)&&i!=self.active&&!t.keep&&!is_excluded(&self.excluded,&t.url)&&t.navigation.is_none()&&!t.downloads.iter().any(download_in_progress)&&t.sleep==Sleep::Awake&&t.page.as_ref().is_some_and(|p|p.check_media(self.ui.hwnd,t.id)){t.sleep=Sleep::Pending;}},_=>{}}}}}
            Event::Action(action) => self.action(action),
            Event::Environment(result) => {
                self.env_pending = false;
                match result {
                    Ok(env) => {
                      if cfg!(feature="clean-release")&&self.ui.env.is_none()&&self.ui.shell.is_none(){
                          if ui::start(&env,self.ui.hwnd,true).is_ok(){
                              self.ui.shared=true;
                              self.ui.env=Some(env.clone());
                          }else{
                              let _=ui::environment(self.ui.hwnd,&self.profile.join("Interface"));
                          }
                      }
                      if !self.tools.waiting.is_empty(){if let Err(e)=web::start_page(&env,self.ui.hwnd,0,None){self.tools.waiting.clear();self.ui.send(&format!("extstatus:Profil açılamadı: {e}"));}} self.env = Some(env); self.start_pending(); }
                    Err(error) => {if cfg!(feature="clean-release")&&self.ui.env.is_none()&&self.ui.shell.is_none(){let _=ui::environment(self.ui.hwnd,&self.profile.join("Interface"));}self.tools.waiting.clear();self.ui.send(&format!("extstatus:WebView2 açılamadı: {error}"));self.environment_failed(error)},
                }
            }
            Event::Page(0,result)=>{let waiting=std::mem::take(&mut self.tools.waiting);match result{Ok(page)=>{self.tools.admin=Some(page);for cmd in waiting{post(self.ui.hwnd,Event::Command(cmd));}},Err(e)=>self.ui.send(&format!("extstatus:Profil açılamadı: {e}"))}}
            Event::Page(id, result) => {
                self.creating = None;
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
                    match result {
                        Ok(page) => {
                            page.set_speed_options(self.blocking, self.lazy_images);
                page.set_turbo_options(self.turbo_hover, self.turbo_no_anim, self.turbo_block_fonts);
                page.set_engine_identity(self.engine_kind);
                            page.set_fingerprint_shield(self.fingerprint_shield);
                            page.set_password_autosave(self.password_autosave);
                            page.set_safe_browsing(self.safe_browsing);
                            self.sync_permission_rules(&page);
                            let tab = &mut self.tabs[index];
                            match tab.target.take() {
                                Some(Target::LocalFile(url)) => {
                                    tab.url=url.to_string();
                                    if let Err(error)=page.open_local_file(&url){
                                        tab.notice=format!("Navigation failed ({:#x})",error.code().0);
                                    }
                                }
                                Some(Target::Url(url) | Target::Extension(url)) => {
                                    tab.url=url.to_string();
                                    if let Err(error) = page.navigate(&url) {
                                        tab.notice = format!("Navigation failed ({:#x})", error.code().0);
                                    }
                                }
                                Some(Target::RustHtml(html)) => {
                                    let _ = page.render_html(&html);
                                }
                                Some(Target::Popup(popup)) => {
                                    tab.popup = true;
                                    if let Err(error) = popup.attach(&page) {
                                        tab.notice = format!("Popup failed to open ({:#x})", error.code().0);
                                    }
                                }
                                None => {}
                            }
                            tab.page = Some(page);
                            if index == self.active { self.select(index, true); }
                            self.setup_sampler();
                        }
                        Err(error) => self.fail_start(index, error),
                    }
                }
                self.start_pending();
            }
            Event::Started(id, nav, time) => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
                    if tab.navigation.is_none_or(|(previous, _)| previous != nav) {
                        tab.navigation = Some((nav, time));
                        tab.stats_epoch += 1;
                        tab.load_ms = None;
                        tab.same_document = false;
                        tab.notice.clear();
                    }
                }
            }
            Event::Finished(id, nav, success, time) => {
                let mut visited=None;
                let mut fallback=None;
                if let Some((_, tab)) = self.tabs.iter_mut().enumerate().find(|(_, tab)| tab.id == id) {
                    if let Some((_, start)) = tab.navigation.filter(|(known, _)| *known == nav) {
                        tab.navigation = None;
                        tab.load_ms = success.then(|| time.saturating_duration_since(start).as_millis());
                        if !success { fallback = tab.https_fallback.take(); }
                        if let Some(ms) = tab.load_ms {
                            self.tools.pages += 1;
                            self.tools.total_load_ms+=ms;
                            if self.recent_loads.len()==12{self.recent_loads.pop_front();}
                            self.recent_loads.push_back((hostname(&tab.url).unwrap_or_default(),ms));
                            if self.jump_worker.is_some()||self.jump_identity.is_some() {
                                visited=jump_list::Entry::new(&tab.url,&tab.title);
                            }
                        }
                        if !success {self.load_failures+=1;}
                        if !success && tab.notice.is_empty() {
                            tab.notice = "Navigation did not complete".into();
                            if tab.url.starts_with("chrome-extension://") {
                                self.ui.send("notice:Eklentinin arayüzü yüklenemedi.");
                            }
                        }
                    }
                }
                if let Some(entry)=visited { self.record_jump(jump_list::Change::Visit(entry)); }
                if let Some(url)=fallback { self.load_failures=self.load_failures.saturating_sub(1); self.go(url); }
                if success&&self.tabs.iter().any(|tab|tab.id==id&&ultimate::store_id(&tab.url).is_some()){
                    self.extra("extensions","");
                }
            }
            Event::PageFocused(id)=>{if self.tabs[self.active].id==id{self.ui.close_menus();}}
            Event::Source(id, new_document) => {
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
                    let tab = &mut self.tabs[index];
                    if let Some(url) = tab.page.as_ref().and_then(Page::source) {
                        if !new_document && !url.eq(&tab.url) && tab.navigation.is_none() {
                            tab.stats_epoch += 1;
                            tab.load_ms = None;
                            tab.same_document = true;
                        }
                        tab.url = url;
                    }
                }
                if !new_document&&self.tabs.iter().any(|tab|tab.id==id&&ultimate::store_id(&tab.url).is_some()){
                    self.extra("extensions","");
                }
            }
            Event::PageFullscreen(id,on)=>self.page_fullscreen(id,on),
            Event::PermissionAsk(id,origin,_kind,args,deferral)=>{
                // only one question at a time; an unanswered one is refused
                self.answer_permission(permissions::state(permissions::Choice::Deny));
                self.permission_prompt=Some((id,args,deferral));
                self.ui.send(&format!("permission-ask:{origin}\t{_kind}"));
            }
            Event::Title(id) => {
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
                    let tab = &mut self.tabs[index];
                    tab.favicon = tab.page.as_ref().and_then(Page::favicon).unwrap_or_default();
                    if let Some(name)=tab.extension_name.as_ref().filter(|_| {
                        tab.url.is_empty() || tab.url=="about:blank" || tab.url.starts_with("chrome-extension://")
                    }) {
                        tab.title.clone_from(name);
                    } else if let Some(title) = tab.page.as_ref().and_then(Page::title).filter(|title| !title.is_empty()) {
                        tab.title = title;
                    }
                }
            }
            Event::Blocked(id) => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.notice = "Blocked unsupported navigation".into();
                }
            }
            Event::Popup(id, popup) => {
                if self.tabs.iter().any(|tab| tab.id == id) {
                    self.new_tab(Some(Target::Popup(popup)));
                }
            }
            Event::PopupClose(id) => {
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id && tab.popup) {
                    self.close(index);
                }
            }
            Event::StoreClick(id, address, remove) => {
                if self.tabs[self.active].id == id {
                    self.extra(if remove {"store-remove-offer"} else {"storefetch"}, &address);
                }
            }
            Event::Download(id, operation) => {
                self.register_download(id, operation);
            }
            Event::DownloadPrompt(id, default_path, total_bytes, args, deferral) => {
                self.next_dl_seq += 1;
                let seq = self.next_dl_seq;
                self.pending_downloads.push((seq, id, args, deferral));
                self.overlay = true;
                let payload = downloads_ui::prompt_payload_json(seq, &default_path, total_bytes);
                self.ui.send(&format!("dl-prompt:{payload}"));
            }
            Event::DownloadFolderPicked(dir) => {
                self.ui.send(&format!("dl-folder:{dir}"));
            }
            Event::DownloadChosen(seq, chosen) => {
                if let Some(pos) = self.pending_downloads.iter().position(|(s, ..)| *s == seq) {
                    let (_, tab_id, args, deferral) = self.pending_downloads.remove(pos);
                    if let Some(path) = chosen {
                        if let Some(parent) = std::path::Path::new(&path).parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        let wide_p: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
                        let _ = args.SetCancel(false);
                        if args.SetResultFilePath(windows::core::PCWSTR(wide_p.as_ptr())).is_ok() {
                            let _ = args.SetHandled(true);
                            if let Ok(op) = args.DownloadOperation() {
                                self.register_download(tab_id, op);
                            }
                        } else {
                            let _ = args.SetHandled(false);
                        }
                    } else {
                        let _ = args.SetCancel(true);
                        let _ = args.SetHandled(true);
                    }
                    let _ = deferral.Complete();
                }
            }
            Event::DownloadUpdated(dl_id) => {
                let completed = self.publish_download_live(dl_id);
                if completed && !self.ui.downloads_open() {
                    self.ui.open_downloads_popup();
                }
            }
            Event::Suspended(id, success) => {
                if let Some(index) = self.tabs.iter().position(|tab| tab.id == id) {
                    let tab = &mut self.tabs[index];
                    if success && tab.sleep==Sleep::Pending && self.tools.split!=Some(id) && index != self.active && !tab.keep && !is_excluded(&self.excluded,&tab.url) {
                        tab.sleep = Sleep::Asleep;
                    } else {
                        tab.sleep = Sleep::Awake;
                        if success {
                            if let Some(page) = &tab.page { page.resume(); }
                        }
                    }
                }
            }
            Event::Failed(id) => {
                if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == id) {
                    tab.failed = true;
                    tab.navigation = None;
                    tab.notice = "WebView2 process failed. Reload to recover.".into();
                }
            }
        }
        self.refresh();
    }

    fn answer_permission(&mut self, state: webview2_com::Microsoft::Web::WebView2::Win32::COREWEBVIEW2_PERMISSION_STATE) -> bool {
        let Some((_,args,deferral)) = self.permission_prompt.take() else { return false };
        unsafe { let _ = args.SetState(state); let _ = deferral.Complete(); }
        true
    }

    /// The profile remembers earlier "always" answers; the rules from the shell replace them
    unsafe fn sync_permission_rules(&self, page: &Page) {
        use webview2_com::{Microsoft::Web::WebView2::Win32::*, SetPermissionStateCompletedHandler};
        use windows::core::Interface;
        let Ok(profile) = page.core.cast::<ICoreWebView2_13>().and_then(|web| web.Profile()) else { return };
        let Ok(profile) = profile.cast::<ICoreWebView2Profile4>() else { return };
        for (origin, kind, choice) in permissions::site_rules() {
            let Some(kind) = permissions::kind(kind) else { continue };
            let handler = SetPermissionStateCompletedHandler::create(Box::new(|_| Ok(())));
            let origin_w = ultimate::wide(&origin);
            let _ = profile.SetPermissionState(kind, windows::core::PCWSTR(origin_w.as_ptr()), permissions::state(choice), &handler);
        }
    }

    unsafe fn register_download(&mut self, tab_id: u32, operation: ICoreWebView2DownloadOperation) {
        self.next_dl_seq += 1;
        let dl_id = self.next_dl_seq;
        let hwnd = self.ui.hwnd;
        let mut tok1 = 0;
        let on_bytes = webview2_com::BytesReceivedChangedEventHandler::create(Box::new(move |_, _| {
            post(hwnd, Event::DownloadUpdated(dl_id));
            Ok(())
        }));
        let _ = operation.add_BytesReceivedChanged(&on_bytes, &mut tok1);
        let mut tok2 = 0;
        let on_state = webview2_com::StateChangedEventHandler::create(Box::new(move |_, _| {
            post(hwnd, Event::DownloadUpdated(dl_id));
            Ok(())
        }));
        let _ = operation.add_StateChanged(&on_state, &mut tok2);
        self.tools.history.push((dl_id, operation.clone()));
        if let Some(tab) = self.tabs.iter_mut().find(|tab| tab.id == tab_id) {
            tab.downloads.retain(download_in_progress);
            tab.downloads.push(operation);
        }
        let _ = self.publish_download_live(dl_id);
        self.ui.open_downloads_popup();
    }

    unsafe fn downloads_snapshot_json(&self) -> String {
        let mut out = String::from("[");
        let mut first = true;
        for (dl_id, d) in self.tools.history.iter().rev().take(30) {
            let mut raw_path = windows::core::PWSTR::null();
            let (mut bytes, mut total) = (0i64, 0i64);
            let mut state = COREWEBVIEW2_DOWNLOAD_STATE::default();
            let mut can_resume = windows::core::BOOL::default();
            let _ = d.BytesReceived(&mut bytes);
            let _ = d.TotalBytesToReceive(&mut total);
            let _ = d.State(&mut state);
            let _ = d.CanResume(&mut can_resume);
            let _ = d.ResultFilePath(&mut raw_path);
            let path_str = webview2_com::take_pwstr(raw_path);
            if !first { out.push(','); }
            first = false;
            use std::fmt::Write as _;
            let _ = write!(
                out,
                "{{\"id\":{},\"state\":{},\"bytes\":{},\"total\":{},\"canResume\":{},\"path\":{}}}",
                dl_id,
                state.0,
                bytes.max(0),
                total.max(0),
                if can_resume.as_bool() { "true" } else { "false" },
                downloads_ui::json_escape(&path_str)
            );
        }
        out.push(']');
        out
    }

    unsafe fn publish_download_live(&self, dl_id: u64) -> bool {
        let Some((_, d)) = self.tools.history.iter().find(|(id, _)| *id == dl_id) else { return false };
        let mut raw_path = windows::core::PWSTR::null();
        let (mut bytes, mut total) = (0i64, 0i64);
        let mut state = COREWEBVIEW2_DOWNLOAD_STATE::default();
        let mut can_resume = windows::core::BOOL::default();
        let _ = d.BytesReceived(&mut bytes);
        let _ = d.TotalBytesToReceive(&mut total);
        let _ = d.State(&mut state);
        let _ = d.CanResume(&mut can_resume);
        let _ = d.ResultFilePath(&mut raw_path);
        let path_str = webview2_com::take_pwstr(raw_path);
        let json = format!(
            "{{\"id\":{},\"state\":{},\"bytes\":{},\"total\":{},\"canResume\":{},\"path\":{}}}",
            dl_id,
            state.0,
            bytes.max(0),
            total.max(0),
            if can_resume.as_bool() { "true" } else { "false" },
            downloads_ui::json_escape(&path_str)
        );
        self.ui.send(&format!("download-live:{json}"));
        self.ui.send(&format!("downloads-list:{}", self.downloads_snapshot_json()));
        state.0 == 2
    }

    fn memory_pressure(&self) -> bool {
        self.sample.is_some_and(|sample| sample.pressure || sample.working_set >= RAM_LIMITS[self.limit])
    }

    unsafe fn refresh(&mut self) {
        let home=self.tabs[self.active].page.is_none();
        if home && self.ui.editor {
            self.ui.editor=false;
            self.ui.send("editor-closed");
            self.resize();
        }
        let full=home||self.overlay;
        if full!=self.ui.full{self.ui.full=full;self.resize();}
        else if !full && (self.bounds.right <= self.bounds.left || self.bounds.bottom <= self.bounds.top) {
            self.bounds = self.ui.layout();
        }
        if let Some(page)=self.tabs.get(self.active).and_then(|t|t.page.as_ref()){
            if self.overlay{page.hide();}
            else{page.show(self.bounds);}
        }
        self.arrange();
        let mut data=url::form_urlencoded::Serializer::new(String::new());
        data.append_pair("home",if home{"1"}else{"0"});
        data.append_pair("stats",&format!("{}|{}|{}",self.tools.pages,self.tools.total_load_ms,self.tabs.iter().filter(|t|t.sleep==Sleep::Asleep).count()));
        data.append_pair("failed",&self.load_failures.to_string());
        data.append_pair("blocked",&page_speed::blocked_total().to_string());
        use std::fmt::Write as _;
        for (host,ms) in &self.recent_loads{
            self.row_buffer.clear();
            let _=write!(self.row_buffer,"{host}\t{ms}");
            data.append_pair("load",&self.row_buffer);
        }
        for (i,t) in self.tabs.iter().enumerate(){let mut flags=String::new();
        for (on,c) in [(self.tools.locks.contains(&t.id),'k'),(i==self.active,'a'),(t.keep,'p'),(t.sleep==Sleep::Asleep,'s'),(t.navigation.is_some(),'l'),(is_excluded(&self.excluded,&t.url),'x'),(t.same_document,'d'),(t.page.as_ref().is_some_and(|p|p.playing_audio()),'m')]{if on{flags.push(c)}}
        self.row_buffer.clear();
        let _=write!(self.row_buffer,"{}\t{}\t",t.id,flags);
        self.row_buffer.extend(t.title.chars().map(|c|if matches!(c,'\t'|'\n'|'\r'){' '}else{c}));
        self.row_buffer.push('\t');
        self.row_buffer.extend(t.url.chars().map(|c|if matches!(c,'\t'|'\n'|'\r'){' '}else{c}));
        self.row_buffer.push('\t');
        self.row_buffer.extend(t.favicon.chars().map(|c|if matches!(c,'\t'|'\n'|'\r'){' '}else{c}));
        self.row_buffer.push('\t');
        if let Some(ms)=t.load_ms{let _=write!(self.row_buffer,"{ms}");}
        let _=write!(self.row_buffer,"\t{}",t.stats_epoch);
        data.append_pair("tab",&self.row_buffer);}
        let msg=data.finish();
        if msg!=self.ui.last {
            self.ui.send(&msg);self.ui.last=msg;
            if self.ui.statistics_open() { self.ui.sync_popup(); }
        }

    }
}

fn form_store_ids(list: &str) -> String {
    url::form_urlencoded::parse(list.as_bytes()).filter_map(|(key,row)|{
        let (id,_)=row.split_once('\t')?;
        (key=="ext"&&ultimate::valid_extension_id(id)).then(||format!("'{id}'"))
    }).collect::<Vec<_>>().join(",")
}

fn hostname(s:&str)->Option<String>{Url::parse(s).ok()?.host_str().map(str::to_owned)}
fn is_local_host(url:&Url)->bool{
    // single-label names are intranet hosts; they rarely have a certificate
    url.host_str().is_none_or(|host| host=="localhost"||host.trim_end_matches('.').ends_with(".localhost")||host.trim_end_matches('.').ends_with(".local")||!host.contains('.')||host.parse::<std::net::IpAddr>().is_ok_and(|ip|ip.is_loopback()))
}
fn is_excluded(set:&std::collections::HashSet<String>,url:&str)->bool{hostname(url).is_some_and(|h|set.contains(&h))}
fn wake(t:&mut Tab){if let Some(p)=&t.page{p.resume();}t.sleep=Sleep::Awake;t.hidden=Instant::now();}
fn download_in_progress(operation: &ICoreWebView2DownloadOperation) -> bool {
    let mut state = COREWEBVIEW2_DOWNLOAD_STATE::default();
    unsafe { operation.State(&mut state).is_err() || state == COREWEBVIEW2_DOWNLOAD_STATE_IN_PROGRESS }
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_DESTROY {
        BROWSER.with(|slot| {
            if let Some(browser)=slot.borrow_mut().take() {
                if let Some(worker)=&browser.jump_worker { worker.flush(); }
            }
        });
        let queue = EVENTS.with(|events| std::mem::take(&mut *events.borrow_mut()));
        drop(queue);
        PostQuitMessage(0);
        return LRESULT(0);
    }
    if msg == WM_NCACTIVATE {
        let no_border = 0xFFFFFFFEu32 as i32; // DWMWA_COLOR_NONE
        let _ = DwmSetWindowAttribute(hwnd, 34, &no_border, 4);
        return LRESULT(1);
    }
    if msg == WM_ACTIVATE {
        let no_border = 0xFFFFFFFEu32 as i32;
        let _ = DwmSetWindowAttribute(hwnd, 34, &no_border, 4);
    }
    if msg == WM_NCCALCSIZE && wp.0 != 0 {
        let params = &mut *(lp.0 as *mut NCCALCSIZE_PARAMS);
        let has_frame = (GetWindowLongW(hwnd, GWL_STYLE) & (WS_THICKFRAME.0 as i32)) != 0;
        if has_frame && IsZoomed(hwnd).as_bool() {
            let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(monitor, &mut info).as_bool() {
                params.rgrc[0] = info.rcWork;
            }
        }
        return LRESULT(0);
    }
    if msg == WM_NCHITTEST && !IsZoomed(hwnd).as_bool() {
        let mut rect = RECT::default();
        if GetWindowRect(hwnd, &mut rect).is_ok() {
            let x = (lp.0 & 0xffff) as i16 as i32;
            let y = ((lp.0 >> 16) & 0xffff) as i16 as i32;
            let border = (8 * compat::dpi_for_window(hwnd).max(96)) / 96;
            let left = x < rect.left + border;
            let right = x >= rect.right - border;
            let top = y < rect.top + border;
            let bottom = y >= rect.bottom - border;
            let hit = match (left, right, top, bottom) {
                (true, _, true, _) => HTTOPLEFT,
                (_, true, true, _) => HTTOPRIGHT,
                (true, _, _, true) => HTBOTTOMLEFT,
                (_, true, _, true) => HTBOTTOMRIGHT,
                (true, _, _, _) => HTLEFT,
                (_, true, _, _) => HTRIGHT,
                (_, _, true, _) => HTTOP,
                (_, _, _, true) => HTBOTTOM,
                _ => 0,
            };
            if hit != 0 { return LRESULT(hit as isize); }
        }
    }
    if msg == WM_GETMINMAXINFO {
        let info = &mut *(lp.0 as *mut MINMAXINFO);
        let dpi = compat::dpi_for_window(hwnd).max(96);
        info.ptMinTrackSize.x = 640 * dpi / 96;
        info.ptMinTrackSize.y = 360 * dpi / 96;
        let has_frame = (GetWindowLongW(hwnd, GWL_STYLE) & (WS_THICKFRAME.0 as i32)) != 0;
        if has_frame {
            let mut mi = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
            let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if GetMonitorInfoW(monitor, &mut mi).as_bool() {
                info.ptMaxPosition.x = mi.rcWork.left - mi.rcMonitor.left;
                info.ptMaxPosition.y = mi.rcWork.top - mi.rcMonitor.top;
                info.ptMaxSize.x = mi.rcWork.right - mi.rcWork.left;
                info.ptMaxSize.y = mi.rcWork.bottom - mi.rcWork.top;
            }
        }
        return LRESULT(0);
    }
    let handled = BROWSER.with(|slot| {
        let Ok(mut slot) = slot.try_borrow_mut() else {
            if msg==EVENT_MESSAGE{SetTimer(Some(hwnd),29,20,None);}
            else if msg==WM_SIZE{SetTimer(Some(hwnd),30,20,None);}
            return false
        };
        let Some(browser) = slot.as_mut() else { return false };
        match msg {
            WM_SIZE => {
                if wp.0 != SIZE_MINIMIZED as usize { browser.resize(); }
            }
            WM_DPICHANGED => {
                let rect = &*(lp.0 as *const RECT);
                let _ = SetWindowPos(hwnd, None, rect.left, rect.top, rect.right - rect.left,
                    rect.bottom - rect.top, SWP_NOZORDER | SWP_NOACTIVATE);
                browser.resize();
            }
            WM_MOVE => {
                browser.ui.extension_popup.reposition_statistics(hwnd);
                if let Some(page) = browser.tabs.get(browser.active).and_then(|t| t.page.as_ref()) {
                    let _ = page.controller.NotifyParentWindowPositionChanged();
                }
            }
            WM_TIMER if wp.0==43=>{browser.extra("host-poll","");},
            WM_TIMER if wp.0==42=>{browser.extra("setuppoll","");},
            WM_TIMER if wp.0==41=>{browser.extra("storepoll","");},
            WM_TIMER if wp.0==30 => {let _=KillTimer(Some(hwnd),30);browser.resize();},
            WM_TIMER if wp.0==29 => {let _=KillTimer(Some(hwnd),29);let _=PostMessageW(Some(hwnd),EVENT_MESSAGE,WPARAM(0),LPARAM(0));},
            EVENT_MESSAGE => loop {
                let event = EVENTS.with(|events| events.borrow_mut().pop_front());
                let Some(event) = event else { break };
                browser.event(event);
            },
            SAMPLE_MESSAGE => browser.read_sample(),
            BACKGROUND_MESSAGE => browser.read_background(),
            WM_TIMER if wp.0 == TIMER => browser.tick(),
            _ => return false,
        }
        true
    });
    if handled { LRESULT(0) } else { DefWindowProcW(hwnd, msg, wp, lp) }
}

fn private_session() -> bool {
    std::env::args_os().any(|arg| arg == "--private")
}

fn default_profile() -> PathBuf {
    let profile_name = if cfg!(feature="fresh-profile") {
        format!("{BRAND} Temiz Başlangıç")
    } else if cfg!(feature="clean-release") {
        format!("{BRAND} Temiz")
    } else {
        BRAND.to_owned()
    };
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir).join(profile_name).join("WebView2")
}

fn startup_options(default: &std::path::Path) -> (PathBuf, Option<String>) {
    let mut profile = default.to_owned();
    let mut initial = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--private" { continue; }
        if arg == "--profile" {
            if let Some(path) = args.next() { profile = PathBuf::from(path); }
        } else if initial.is_none() {
            initial = arg.into_string().ok();
        }
    }
    if profile.is_relative() {
        if let Ok(cwd)=std::env::current_dir() { profile=cwd.join(profile); }
    }
    (profile, initial)
}

#[repr(C)]
pub(crate) struct Margins { pub left: i32, pub right: i32, pub top: i32, pub bottom: i32 }
#[link(name="dwmapi")]
extern "system" {
    pub(crate) fn DwmSetWindowAttribute(hwnd:HWND,attr:u32,value:*const i32,size:u32)->i32;
    pub(crate) fn DwmExtendFrameIntoClientArea(hwnd:HWND,margins:*const Margins)->i32;
}
pub(crate) unsafe fn apply_window_backdrop(hwnd: HWND, mode: u8, dark: bool) {
    if hwnd.0.is_null() { return; }
    let dark_val = i32::from(dark);
    let _ = DwmSetWindowAttribute(hwnd, 20, &dark_val, 4);
    let corner = 2i32; // DWMWCP_ROUND
    let _ = DwmSetWindowAttribute(hwnd, 33, &corner, 4);
    let no_border = 0xFFFFFFFEu32 as i32; // DWMWA_COLOR_NONE — eliminates white outline in screenshot/inactive mode
    let _ = DwmSetWindowAttribute(hwnd, 34, &no_border, 4);
    let margins = if mode > 0 {
        Margins { left: -1, right: -1, top: -1, bottom: -1 }
    } else {
        Margins { left: 0, right: 0, top: 1, bottom: 0 }
    };
    let _ = DwmExtendFrameIntoClientArea(hwnd, &margins);
    // 1 = DWMSBT_NONE, 2 = DWMSBT_MAINWINDOW (Mica), 3 = DWMSBT_TRANSIENTWINDOW (Acrylic), 4 = DWMSBT_TABBEDWINDOW (Mica Alt)
    let backdrop = match mode { 3 => 4i32, 2 => 3i32, 1 => 2i32, _ => 1i32 };
    let _ = DwmSetWindowAttribute(hwnd, 38, &backdrop, 4);
}
#[link(name="winmm")]
extern "system" {
    fn timeBeginPeriod(period: u32) -> u32;
    fn timeEndPeriod(period: u32) -> u32;
}
#[repr(C)]
struct ProcessPowerThrottlingState { version: u32, control_mask: u32, state_mask: u32 }
#[link(name="kernel32")]
extern "system" {
    fn SetProcessInformation(process: windows::Win32::Foundation::HANDLE, class: u32, info: *const std::ffi::c_void, len: u32) -> i32;
}
unsafe fn run() -> Result<()> {
    let _ = timeBeginPeriod(1);
    {
        use windows::Win32::System::Threading::{GetCurrentProcess, SetPriorityClass, ABOVE_NORMAL_PRIORITY_CLASS};
        let proc_h = GetCurrentProcess();
        let _ = SetPriorityClass(proc_h, ABOVE_NORMAL_PRIORITY_CLASS);
        // Disable Windows 11 EcoQoS Power Throttling so P-cores stay responsive during browsing & benchmarks
        let throttle = ProcessPowerThrottlingState { version: 1, control_mask: 1, state_mask: 0 };
        let _ = SetProcessInformation(proc_h, 4, &throttle as *const _ as *const std::ffi::c_void, std::mem::size_of::<ProcessPowerThrottlingState>() as u32);
    }
    compat::enable_dpi_awareness();
    let default_profile=default_profile();
    let (launch_profile, initial)=startup_options(&default_profile);
    let identity=jump_list::Identity::new(&launch_profile,&default_profile).ok();
    if let Some(identity)=&identity { identity.identify_process(); }
    let instance = GetModuleHandleW(None)?.into();
    let class = WNDCLASSW {
        lpfnWndProc: Some(wndproc), hInstance: instance, lpszClassName: w!("NegativeBrowser"),
        hIcon: LoadIconW(Some(instance),windows::core::PCWSTR(1 as *const u16)).unwrap_or_default(), hCursor: LoadCursorW(None, IDC_ARROW)?, hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
        ..Default::default()
    };
    if RegisterClassW(&class) == 0 { return Err(Error::from_thread()); }
    let hwnd = CreateWindowExW(WINDOW_EX_STYLE::default(), class.lpszClassName, WINDOW_TITLE,
        WS_POPUP | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_CLIPCHILDREN, CW_USEDEFAULT, CW_USEDEFAULT, 1150, 780,
        None, None, Some(instance), None)?;
    if let Some(identity)=&identity { let _=identity.identify_window(hwnd); }
    let temporary = private_session().then(|| {
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
        std::env::temp_dir().join(format!("{BRAND}-private-{}-{stamp}",std::process::id()))
    });
    let profile=temporary.clone().unwrap_or_else(||launch_profile.clone());
    let jump_identity=if temporary.is_none(){identity}else{None};
    apply_window_backdrop(hwnd, 0, true); let ui = ui::Ui::new(hwnd)?;
    let _ = SetWindowPos(hwnd, None, 0, 0, 0, 0, SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
    BROWSER.with(|slot| { slot.replace(Some(Browser::new(ui, profile, launch_profile, jump_identity))); });
    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = UpdateWindow(hwnd);
    if let Some(input)=initial {post(hwnd,Event::Command(format!("go {input}")));}
    let mut msg = MSG::default();
    loop {
        let status = GetMessageW(&mut msg, None, 0, 0).0;
        if status == 0 { break; }
        if status == -1 { return Err(Error::from_thread()); }
        if matches!(msg.message, WM_KEYDOWN | WM_SYSKEYDOWN) {
            let action=shortcut(msg.wParam.0 as u32);
            if let Some(action) = action {
                post(hwnd, Event::Action(action));
                continue;
            }
        }
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    BROWSER.with(|slot| { slot.replace(None); });
    if let Some(temporary) = temporary {
        for _ in 0..5 {
            if std::fs::remove_dir_all(&temporary).is_ok() || !temporary.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(120));
        }
    }
    let _ = timeEndPeriod(1);
    Ok(())
}

fn main() {
    unsafe {
        let result = CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().and_then(|()| {
            let result = run();
            CoUninitialize();
            result
        });
        if let Err(error) = result {
            let message: Vec<_> = format!("{BRAND} could not start. {error}")
                .encode_utf16().chain(Some(0)).collect();
            MessageBoxW(None, windows::core::PCWSTR(message.as_ptr()), WINDOW_TITLE, MB_OK | MB_ICONERROR);
        }
    }
}





