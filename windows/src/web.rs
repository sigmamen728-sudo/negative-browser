use std::{path::Path, os::windows::ffi::OsStrExt, time::Instant};
use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{BOOL, Error, Interface, PCWSTR, PWSTR, Result},
    Win32::Foundation::{E_POINTER, HWND, RECT},
};

use crate::{post, policy::web_url, shortcut, Event, permissions};

pub struct Page {
    pub controller: ICoreWebView2Controller,
    pub core: ICoreWebView2,
    sleeper: Option<ICoreWebView2_3>,
    audio: Option<ICoreWebView2_8>,
    options: std::rc::Rc<crate::page_speed::Options>,
    local_file: std::rc::Rc<std::cell::RefCell<Option<Url>>>,
    last_bounds: std::cell::Cell<Option<RECT>>,
    visible: std::cell::Cell<bool>,
}

impl Drop for Page {
    fn drop(&mut self) {
        unsafe { let _ = self.controller.Close(); }
    }
}

pub struct Popup {
    args: ICoreWebView2NewWindowRequestedEventArgs,
    deferred: ICoreWebView2Deferral,
}

impl Popup {
    pub fn attach(&self, page: &Page) -> Result<()> {
        unsafe { self.args.SetNewWindow(&page.core) }
    }
}

impl Drop for Popup {
    fn drop(&mut self) {
        unsafe { let _ = self.deferred.Complete(); }
    }
}

pub fn start_environment(hwnd: HWND, profile: &Path, standalone_runtime: Option<&Path>) -> Result<()> {
    let directory: Vec<_> = profile.as_os_str().encode_wide().chain(Some(0)).collect();
    let runtime_dir: Option<Vec<u16>> = crate::rust_engine::resolve_standalone_runtime(standalone_runtime)
        .map(|p| p.as_os_str().encode_wide().chain(Some(0)).collect());
    let ready = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |result, env| {
        post(hwnd, Event::Environment(result.and_then(|()| env.ok_or(Error::from(E_POINTER)))));
        Ok(())
    }));
    let opts=CoreWebView2EnvironmentOptions::default();
    unsafe{
        opts.set_additional_browser_arguments(
            "--enable-gpu-rasterization --enable-gpu-compositing --enable-accelerated-2d-canvas --enable-oop-rasterization --enable-zero-copy --ignore-gpu-blocklist --enable-features=ParallelDownloading,BackForwardCache,CanvasOopRasterization,WebAssemblyTiering --disable-features=CalculateNativeWinOcclusion,Translate,OptimizationHints,MediaRouter --disable-background-timer-throttling --disable-renderer-backgrounding --disable-backgrounding-occluded-windows --disable-extensions-http-throttling --disable-renderer-priority-management --disable-background-media-suspend --disable-hang-monitor --disable-client-side-phishing-detection --no-first-run".into()
        );
        opts.set_are_browser_extensions_enabled(true);
    }
    let opts:ICoreWebView2EnvironmentOptions=opts.into();
    let browser_folder = runtime_dir.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr()));
    unsafe { CreateCoreWebView2EnvironmentWithOptions(
        browser_folder, PCWSTR(directory.as_ptr()), &opts, &ready,
    ) }
}

pub fn start_page(env: &ICoreWebView2Environment, hwnd: HWND, id: u32, extension: Option<String>) -> Result<()> {
    let network_env = env.clone();
    let ready = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |result, controller| {
        let page = result.and_then(|()| {
            let controller = controller.ok_or(Error::from(E_POINTER))?;
            unsafe {
                let result = Page::new(&controller, hwnd, id, extension.clone(), &network_env);
                if result.is_err() {
                    let _ = controller.Close();
                }
                result
            }
        });
        post(hwnd, Event::Page(id, page));
        Ok(())
    }));
    unsafe {
        if crate::private_session() {
            let env = env.cast::<ICoreWebView2Environment10>()?;
            let options = env.CreateCoreWebView2ControllerOptions()?;
            options.SetIsInPrivateModeEnabled(true)?;
            env.CreateCoreWebView2ControllerWithOptions(hwnd, &options, &ready)
        } else {
            env.CreateCoreWebView2Controller(hwnd, &ready)
        }
    }
}

impl Page {
    unsafe fn new(controller: &ICoreWebView2Controller, hwnd: HWND, id: u32, extension: Option<String>, env: &ICoreWebView2Environment) -> Result<Self> {
        controller.SetIsVisible(false)?;
        let core = controller.CoreWebView2()?;
        let options = std::rc::Rc::new(crate::page_speed::Options::default());
        if id != 0 && extension.is_none() {
            crate::page_speed::install_filter(&core, env, options.clone());
        }
        let settings = core.Settings()?;
        settings.SetIsWebMessageEnabled(false)?;
        settings.SetAreHostObjectsAllowed(false)?;
        let _ = settings.SetIsStatusBarEnabled(false);
        if id != 0 && extension.is_none() {
            apply_chrome_identity(&core, &settings);
        }
        let mut token = 0;
        let key = AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut kind = COREWEBVIEW2_KEY_EVENT_KIND::default();
                let mut vk = 0;
                args.KeyEventKind(&mut kind)?;
                args.VirtualKey(&mut vk)?;
                if matches!(kind, COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN | COREWEBVIEW2_KEY_EVENT_KIND_SYSTEM_KEY_DOWN) {
                    if let Some(action) = shortcut(vk) {
                        args.SetHandled(true)?;
                        post(hwnd, Event::Action(action));
                    }
                }
            }
            Ok(())
        }));
        controller.add_AcceleratorKeyPressed(&key, &mut token)?;
        if id != 0 && extension.is_none() {
            // Native right-click menu item: "Düzenle (Beta)" (local visual editor)
            if let (Ok(web11), Ok(env9)) = (core.cast::<ICoreWebView2_11>(), env.cast::<ICoreWebView2Environment9>()) {
                let menu_env = env9.clone();
                let ctx_handler = ContextMenuRequestedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        if let Ok(items) = args.MenuItems() {
                            if let Ok(sep) = menu_env.CreateContextMenuItem(PCWSTR::null(), None, COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_SEPARATOR) {
                                let mut cnt = 0;
                                if items.Count(&mut cnt).is_ok() {
                                    let _ = items.InsertValueAtIndex(cnt, &sep);
                                }
                            }
                            if let Ok(edit_item) = menu_env.CreateContextMenuItem(windows::core::w!("Düzenle (Beta)"), None, COREWEBVIEW2_CONTEXT_MENU_ITEM_KIND_COMMAND) {
                                let mut sel_tok = 0;
                                let sel_handler = CustomItemSelectedEventHandler::create(Box::new(move |_, _| {
                                    post(hwnd, Event::Command("editor-open".to_owned()));
                                    Ok(())
                                }));
                                let _ = edit_item.add_CustomItemSelected(&sel_handler, &mut sel_tok);
                                let mut cnt = 0;
                                if items.Count(&mut cnt).is_ok() {
                                    let _ = items.InsertValueAtIndex(cnt, &edit_item);
                                }
                            }
                        }
                    }
                    Ok(())
                }));
                let _ = web11.add_ContextMenuRequested(&ctx_handler, &mut token);
            }
            // Without a decision here Chromium keeps its own prompt answers in the profile
            let permission = PermissionRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    if let Some((origin, kind)) = permissions::request(id, &args) {
                        match args.GetDeferral() {
                            Ok(deferral) => post(hwnd, Event::PermissionAsk(id, origin, kind, args.clone(), deferral)),
                            Err(_) => { let _ = args.SetState(COREWEBVIEW2_PERMISSION_STATE_DENY); }
                        }
                    }
                }
                Ok(())
            }));
            core.add_PermissionRequested(&permission, &mut token)?;
        }
        let focus=FocusChangedEventHandler::create(Box::new(move|_,_|{
            post(hwnd,Event::PageFocused(id));
            Ok(())
        }));
        controller.add_GotFocus(&focus,&mut token)?;
        let local_file=std::rc::Rc::new(std::cell::RefCell::new(None::<Url>));
        let selected_file=local_file.clone();
        let starting = NavigationStartingEventHandler::create(Box::new(move |sender, args| {
            if let Some(args) = args {
                let mut uri = PWSTR::null();
                args.Uri(&mut uri)?;
                let uri = take_pwstr(uri);
                let remove = uri == "https://chromewebstore.google.com/.well-known/negative-remove";
                if remove || uri == "https://chromewebstore.google.com/.well-known/negative-install" {
                    args.SetCancel(true)?;
                    let mut user = BOOL::default();
                    args.IsUserInitiated(&mut user)?;
                    if let Some(sender) = sender.filter(|_| user.as_bool()) {
                        let mut current = PWSTR::null();
                        sender.Source(&mut current)?;
                        let address = take_pwstr(current);
                        if crate::ultimate::store_id(&address).is_some() {
                            post(hwnd, Event::StoreClick(id, address, remove));
                        }
                    }
                    return Ok(());
                }
                if !allowed(&uri) && !permitted_file(&uri, selected_file.borrow().as_ref()) && !extension.as_ref().is_some_and(|id| {
                    crate::extension_pages::is_extension_url(&uri,id)
                }) {
                    args.SetCancel(true)?;
                    post(hwnd, Event::Blocked(id));
                    return Ok(());
                }
                let mut nav = 0;
                args.NavigationId(&mut nav)?;
                post(hwnd, Event::Started(id, nav, Instant::now()));
            }
            Ok(())
        }));
        core.add_NavigationStarting(&starting, &mut token)?;
        let completed = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut nav = 0;
                let mut success = BOOL::default();
                args.NavigationId(&mut nav)?;
                args.IsSuccess(&mut success)?;
                post(hwnd, Event::Finished(id, nav, success.as_bool(), Instant::now()));
            }
            Ok(())
        }));
        core.add_NavigationCompleted(&completed, &mut token)?;
        if let Ok(web) = core.cast::<ICoreWebView2_2>() {
            let content_options = options.clone();
            let ready = DOMContentLoadedEventHandler::create(Box::new(move |sender, _| {
                if let Some(sender) = sender {
                    let mut source = PWSTR::null();
                    sender.Source(&mut source)?;
                    let source = take_pwstr(source);
                    if source.starts_with("https://") || source.starts_with("http://") {
                        execute(&sender, crate::visual_editor::AUTO_RESTORE_SCRIPT);
                        if content_options.fingerprint_shield.get() {
                            if let Ok(u) = Url::parse(&source) {
                                let host = u.host_str().unwrap_or_default();
                                if !host.eq_ignore_ascii_case("browserbench.org")
                                    && !host.eq_ignore_ascii_case("localhost")
                                    && !crate::page_speed::is_shield_disabled(host)
                                {
                                    execute(&sender, crate::page_speed::FINGERPRINT_SHIELD_JS);
                                }
                            }
                        }
                        if content_options.lazy_images.get() {
                            execute(&sender, crate::ui_assets::LAZY_IMAGES_JS);
                        }
                        if content_options.turbo_hover.get() {
                            execute(&sender, crate::page_speed::TURBO_HOVER_PREFETCH_JS);
                        }
                        if content_options.turbo_no_anim.get() {
                            execute(&sender, crate::page_speed::TURBO_NO_ANIM_JS);
                        }
                    }
                    let script = if source.starts_with("https://chromewebstore.google.com/") {
                        Some(crate::ui_assets::STORE_PAGE_JS.replace("__BROWSER_NAME__", crate::BRAND))
                    } else if Url::parse(&source).is_ok_and(|url| {
                        url.origin().ascii_serialization() == "https://www.google.com" && url.path() == "/search"
                    }) {
                        let logo = crate::ui_assets::NEGATIVE_SEARCH_LOGO_B64;
                        Some(crate::ui_assets::SEARCH_BRAND_JS.replace("__BROWSER_NAME__", crate::BRAND)
                            .replace("__SEARCH_LOGO_BASE64__", logo.trim()))
                    } else { None };
                    if let Some(script) = script {
                        execute(&sender, &script);
                    }
                }
                Ok(())
            }));
            let _ = web.add_DOMContentLoaded(&ready, &mut token);
        }
        let source = SourceChangedEventHandler::create(Box::new(move |_, args| {
            let mut is_new = BOOL::default();
            if let Some(args) = args { args.IsNewDocument(&mut is_new)?; }
            post(hwnd, Event::Source(id, is_new.as_bool()));
            Ok(())
        }));
        core.add_SourceChanged(&source, &mut token)?;
        let title = DocumentTitleChangedEventHandler::create(Box::new(move |_, _| {
            post(hwnd, Event::Title(id));
            Ok(())
        }));
        core.add_DocumentTitleChanged(&title, &mut token)?;
        let video_core = core.clone();
        let video_fullscreen = ContainsFullScreenElementChangedEventHandler::create(Box::new(move |_, _| {
            let mut full = BOOL::default();
            let on = unsafe { video_core.ContainsFullScreenElement(&mut full).is_ok() && full.as_bool() };
            post(hwnd, Event::PageFullscreen(id, on));
            Ok(())
        }));
        core.add_ContainsFullScreenElementChanged(&video_fullscreen, &mut token)?;
        if let Ok(web) = core.cast::<ICoreWebView2_15>() {
            let favicon = FaviconChangedEventHandler::create(Box::new(move |_, _| {
                post(hwnd, Event::Title(id));
                Ok(())
            }));
            let _ = web.add_FaviconChanged(&favicon, &mut token);
        }
        let popup = NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                args.SetHandled(true)?;
                let mut user = BOOL::default();
                let mut uri = PWSTR::null();
                args.IsUserInitiated(&mut user)?;
                args.Uri(&mut uri)?;
                let uri = take_pwstr(uri);
                if user.as_bool() && (uri.is_empty() || allowed(&uri)) {
                    let deferred = args.GetDeferral()?;
                    post(hwnd, Event::Popup(id, Popup { args, deferred }));
                }
            }
            Ok(())
        }));
        core.add_NewWindowRequested(&popup, &mut token)?;
        let close = WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
            post(hwnd, Event::PopupClose(id));
            Ok(())
        }));
        core.add_WindowCloseRequested(&close, &mut token)?;
        let failed = ProcessFailedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND::default();
                args.ProcessFailedKind(&mut kind)?;
                if matches!(kind, COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED
                    | COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED) {
                    post(hwnd, Event::Failed(id));
                }
            }
            Ok(())
        }));
        core.add_ProcessFailed(&failed, &mut token)?;
        if let Ok(downloads) = core.cast::<ICoreWebView2_4>() {
            let download = DownloadStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut raw_path = PWSTR::null();
                    let _ = args.ResultFilePath(&mut raw_path);
                    let default_path = take_pwstr(raw_path);
                    let mut dl_uri = String::new();
                    let mut total_bytes: i64 = 0;
                    if let Ok(op) = args.DownloadOperation() {
                        let mut raw_uri = PWSTR::null();
                        if op.Uri(&mut raw_uri).is_ok() {
                            dl_uri = take_pwstr(raw_uri);
                        }
                        let _ = op.TotalBytesToReceive(&mut total_bytes);
                    }
                    let uri_low = dl_uri.to_ascii_lowercase();
                    let is_crx = default_path.to_ascii_lowercase().ends_with(".crx")
                        || uri_low.contains("clients2.google.com/service/update2/crx")
                        || uri_low.contains("clients2.googleusercontent.com/crx")
                        || uri_low.split('?').next().unwrap_or("").ends_with(".crx");
                    if is_crx {
                        let _ = args.SetCancel(true);
                        let _ = args.SetHandled(true);
                        if let Some(ext_id) = extract_crx_id(&dl_uri) {
                            post(hwnd, Event::Command(format!("storefetch {ext_id}")));
                        } else if !dl_uri.is_empty() {
                            post(hwnd, Event::Command(format!("crx-url {dl_uri}")));
                        }
                        return Ok(());
                    }
                    match args.GetDeferral() {
                        Ok(deferral) => post(hwnd, Event::DownloadPrompt(id, default_path, total_bytes, args.clone(), deferral)),
                        Err(_) => post(hwnd, Event::Download(id, args.DownloadOperation()?)),
                    }
                }
                Ok(())
            }));
            downloads.add_DownloadStarting(&download, &mut token)?;
        }
        Ok(Self {
            local_file,
            options,
            last_bounds: std::cell::Cell::new(None),
            visible: std::cell::Cell::new(false),
            controller: controller.clone(),
            sleeper: core.cast().ok(),
            audio: core.cast().ok(),
            core,
        })
    }

    pub fn set_password_autosave(&self, enabled: bool) {
        unsafe {
            if let Ok(settings)=self.core.Settings().and_then(|settings|settings.cast::<ICoreWebView2Settings4>()){
                let _=settings.SetIsPasswordAutosaveEnabled(enabled);
            }
        }
    }

    /// SmartScreen reputation checks for downloads and navigations; older runtimes ignore it
    pub fn set_safe_browsing(&self, enabled: bool) {
        unsafe {
            if let Ok(settings)=self.core.Settings().and_then(|settings|settings.cast::<ICoreWebView2Settings8>()){
                let _=settings.SetIsReputationCheckingRequired(enabled);
            }
        }
    }

    pub fn playing_audio(&self) -> bool {
        let Some(audio)=&self.audio else { return false };
        let mut playing=BOOL::default();
        unsafe { audio.IsDocumentPlayingAudio(&mut playing).is_ok() && playing.as_bool() }
    }

    pub fn set_media_paused(&self, paused: bool) {
        unsafe { execute(&self.core,&format!("(()=>{{for(const m of document.querySelectorAll('video,audio')){{if({paused})m.pause();else m.play().catch(()=>{{}})}}}})()")); }
    }

    pub fn set_speed_options(&self, blocking: u8, lazy_images: bool) {
        self.options.blocking.set(blocking);
        self.options.lazy_images.set(lazy_images);
    }

    pub fn set_turbo_options(&self, hover: bool, no_anim: bool, block_fonts: bool) {
        self.options.turbo_hover.set(hover);
        self.options.turbo_no_anim.set(no_anim);
        self.options.turbo_block_fonts.set(block_fonts);
    }

    pub unsafe fn render_html(&self, html: &str) -> Result<()> {
        let wide: Vec<u16> = html.encode_utf16().chain(Some(0)).collect();
        self.core.NavigateToString(PCWSTR(wide.as_ptr()))
    }

    pub unsafe fn set_engine_identity(&self, kind: crate::rust_engine::EngineKind) {
        if let Ok(settings) = self.core.Settings() {
            if let Ok(s2) = settings.cast::<ICoreWebView2Settings2>() {
                let ua = match kind {
                    crate::rust_engine::EngineKind::FirefoxCompat => {
                        windows::core::w!("Mozilla/5.0 (Windows NT 10.0; Win64; x64; rv:136.0) Gecko/20100101 Firefox/136.0")
                    }
                    _ => {
                        windows::core::w!("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/135.0.0.0 Safari/537.36")
                    }
                };
                let _ = s2.SetUserAgent(ua);
            }
        }
    }

    pub fn set_fingerprint_shield(&self, enabled: bool) {
        self.options.fingerprint_shield.set(enabled);
    }

    pub fn preconnect(&self, origin: &str) {
        // typed_origin only returns a serialized HTTPS origin with a validated DNS name.
        let script = format!(r#"(()=>{{
            if(location.protocol!=='https:' && location.protocol!=='http:')return;
            const href='{origin}';
            if(location.origin===href)return;
            let hint=document.querySelector('link[data-negative-preconnect]');
            if(hint?.href===href+'/')return;
            if(hint)hint.remove();
            hint=document.createElement('link');
            hint.rel='preconnect';
            hint.href=href;
            hint.dataset.negativePreconnect='';
            document.head?.append(hint);
        }})()"#);
        unsafe { execute(&self.core, &script); }
    }

    pub fn set_store_extensions(&self, ids: &str) {
        let script=format!("window.__browserStoreInstalled=[{ids}]; window.dispatchEvent(new Event('browser-store-state'));");
        unsafe { execute(&self.core,&script); }
    }

    pub fn source(&self) -> Option<String> {
        let mut value = PWSTR::null();
        unsafe { self.core.Source(&mut value).ok()?; }
        Some(take_pwstr(value))
    }

    pub fn title(&self) -> Option<String> {
        let mut value = PWSTR::null();
        unsafe { self.core.DocumentTitle(&mut value).ok()?; }
        Some(take_pwstr(value))
    }

    pub fn open_local_file(&self, url: &Url) -> Result<()> {
        self.local_file.replace(Some(url.clone()));
        self.navigate(url)
    }

    pub fn navigate(&self, url: &Url) -> Result<()> {
        let uri: Vec<u16> = url.as_str().encode_utf16().chain(Some(0)).collect();
        unsafe { self.core.Navigate(PCWSTR(uri.as_ptr())) }
    }

    pub fn bounds(&self, rect: RECT) {
        if self.last_bounds.get().is_some_and(|previous| {
            (previous.left, previous.top, previous.right, previous.bottom) ==
                (rect.left, rect.top, rect.right, rect.bottom)
        }) { return; }
        if unsafe { self.controller.SetBounds(rect) }.is_ok() {
            self.last_bounds.set(Some(rect));
        }
    }

    pub fn show(&self, rect: RECT) {
        self.bounds(rect);
        if !self.visible.get() {
            self.resume();
            if unsafe { self.controller.SetIsVisible(true) }.is_ok() { self.visible.set(true); }
        }
    }

    pub fn hide(&self) {
        if self.visible.get() && unsafe { self.controller.SetIsVisible(false) }.is_ok() { self.visible.set(false); }
    }

    pub fn resume(&self) {
        if let Some(web) = &self.sleeper {
            unsafe { let _ = web.Resume(); }
        }
    }

    pub fn favicon(&self)->Option<String>{let web=self.core.cast::<ICoreWebView2_15>().ok()?;let mut p=PWSTR::null();unsafe{web.FaviconUri(&mut p).ok()?;}let s=take_pwstr(p);if s.starts_with("https://")||s.starts_with("data:image/png;base64,"){Some(s)}else{None}}
    pub fn check_media(&self,hwnd:HWND,id:u32)->bool{
        let script=r#"(()=>{function busy(root){for(const el of root.querySelectorAll('*')){if((el.localName==='video'||el.localName==='audio')&&!el.paused&&!el.ended)return true;if(el.shadowRoot&&busy(el.shadowRoot))return true;if(el.localName==='iframe'&&(!el.contentDocument||busy(el.contentDocument)))return true}return false}try{return !busy(document)}catch{return false}})()"#;
        let text:Vec<_>=script.encode_utf16().chain(Some(0)).collect();
        let cb=ExecuteScriptCompletedHandler::create(Box::new(move|hr,value|{post(hwnd,Event::MediaChecked(id,hr.is_ok()&&value=="true"));Ok(())}));
        unsafe{self.core.ExecuteScript(PCWSTR(text.as_ptr()),&cb).is_ok()}
    }
    pub fn suspend(&self, hwnd: HWND, id: u32) -> bool {
        let (Some(audio), Some(web)) = (&self.audio, &self.sleeper) else { return false };
        unsafe {
            let mut playing = BOOL::default();
            if audio.IsDocumentPlayingAudio(&mut playing).is_err() || playing.as_bool() {
                return false;
            }
            let done = TrySuspendCompletedHandler::create(Box::new(move |result, suspended| {
                post(hwnd, Event::Suspended(id, result.is_ok() && suspended));
                Ok(())
            }));
            web.TrySuspend(&done).is_ok()
        }
    }
}

fn permitted_file(uri: &str, selected: Option<&Url>) -> bool {
    let Some(selected)=selected else{return false};
    Url::parse(uri).is_ok_and(|mut candidate|{
        candidate.set_fragment(None);
        candidate.scheme()=="file"&&candidate==*selected
    })
}

fn extract_crx_id(uri: &str) -> Option<String> {
    for needle in ["id%3d", "id%3D", "id="] {
        if let Some(pos) = uri.find(needle) {
            let rest = &uri[pos + needle.len()..];
            let cand: String = rest.chars().take(32).collect();
            if cand.len() == 32 && cand.bytes().all(|b| (b'a'..=b'p').contains(&b)) {
                return Some(cand);
            }
        }
    }
    None
}

fn allowed(uri: &str) -> bool {
    uri == "about:blank"
        || uri.starts_with("blob:https://")
        || uri.starts_with("blob:http://")
        || Url::parse(uri).is_ok_and(|url| web_url(&url))
}

fn strip_edge_from_ua(ua: &str) -> (String, String) {
    let mut cleaned = ua.to_owned();
    for marker in [" Edg/", " EdgA/", " EdgiOS/", " wv"] {
        if let Some(pos) = cleaned.find(marker) {
            let end = cleaned[pos + 1..]
                .find(' ')
                .map(|p| pos + 1 + p)
                .unwrap_or(cleaned.len());
            cleaned.replace_range(pos..end, "");
        }
    }
    let major = cleaned
        .split("Chrome/")
        .nth(1)
        .and_then(|s| s.split('.').next())
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .unwrap_or("134")
        .to_owned();
    let full = cleaned
        .split("Chrome/")
        .nth(1)
        .and_then(|s| s.split_whitespace().next())
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit() || b == b'.'))
        .unwrap_or("134.0.0.0")
        .to_owned();
    let _ = full;
    (cleaned.trim().to_owned(), major)
}

/// Makes WebView2 present a 100% authentic Google Chrome identity (User-Agent, Sec-CH-UA,
/// navigator.userAgentData) using its real underlying Chromium version, and hides residual
/// "Download Chrome" promo callouts on Google domains (without affecting search results).
unsafe fn apply_chrome_identity(core: &ICoreWebView2, settings: &ICoreWebView2Settings) {
    let Ok(s2) = settings.cast::<ICoreWebView2Settings2>() else { return };
    let mut raw_ua = PWSTR::null();
    if s2.UserAgent(&mut raw_ua).is_err() { return; }
    let orig_ua = take_pwstr(raw_ua);
    let (chrome_ua, major) = strip_edge_from_ua(&orig_ua);
    let ua_w: Vec<u16> = chrome_ua.encode_utf16().chain(Some(0)).collect();
    let _ = s2.SetUserAgent(PCWSTR(ua_w.as_ptr()));

    // Override HTTP Sec-CH-UA Client Hints at the Chromium network layer via CDP
    let full_ver = format!("{major}.0.0.0");
    let cdp_params = format!(
        r#"{{"userAgent":"{}","userAgentMetadata":{{"brands":[{{"brand":"Google Chrome","version":"{}"}},{{"brand":"Chromium","version":"{}"}},{{"brand":"Not:A-Brand","version":"24"}}],"fullVersionList":[{{"brand":"Google Chrome","version":"{}"}},{{"brand":"Chromium","version":"{}"}},{{"brand":"Not:A-Brand","version":"24.0.0.0"}}],"platform":"Windows","platformVersion":"15.0.0","architecture":"x86","model":"","mobile":false,"bitness":"64","wow64":false}}}}"#,
        chrome_ua.replace('\\', "\\\\").replace('"', "\\\""),
        major, major, full_ver, full_ver
    );
    let method_w: Vec<u16> = "Emulation.setUserAgentOverride\0".encode_utf16().collect();
    let params_w: Vec<u16> = cdp_params.encode_utf16().chain(Some(0)).collect();
    let _ = core.CallDevToolsProtocolMethod(PCWSTR(method_w.as_ptr()), PCWSTR(params_w.as_ptr()), None);

    // Run before any page script executes: align JS navigator.userAgentData & hide Google Chrome promo banners
    let init_js = format!(
        r#"(()=>{{try{{
const major="{major}",full="{full_ver}";
const brands=[{{brand:"Google Chrome",version:major}},{{brand:"Chromium",version:major}},{{brand:"Not:A-Brand",version:"24"}}];
const fullList=[{{brand:"Google Chrome",version:full}},{{brand:"Chromium",version:full}},{{brand:"Not:A-Brand",version:"24.0.0.0"}}];
const origUad=navigator.userAgentData;
if(origUad){{
  const mapList=arr=>Array.isArray(arr)?arr.map(b=>b&&/edge/i.test(b.brand)?{{...b,brand:"Google Chrome"}}:b):brands;
  const fakeUad=Object.create(Object.getPrototypeOf(origUad));
  Object.defineProperty(fakeUad,'brands',{{get:()=>brands,enumerable:true}});
  Object.defineProperty(fakeUad,'mobile',{{get:()=>false,enumerable:true}});
  Object.defineProperty(fakeUad,'platform',{{get:()=>"Windows",enumerable:true}});
  fakeUad.toJSON=()=>({{brands,mobile:false,platform:"Windows"}});
  fakeUad.getHighEntropyValues=hints=>origUad.getHighEntropyValues(hints).then(v=>({{
    ...v,brands,fullVersionList:fullList,uaFullVersion:full,platform:"Windows",mobile:false
  }})).catch(()=>({{brands,fullVersionList:fullList,uaFullVersion:full,platform:"Windows",mobile:false}}));
  try{{Object.defineProperty(Navigator.prototype,'userAgentData',{{get:()=>fakeUad,configurable:true}});}}catch{{}}
}}
const host=location.hostname.toLowerCase();
if(host==='google.com'||host.endsWith('.google.com')||/\.google\.[a-z]{{2,3}}(\.[a-z]{{2}})?$/.test(host)){{
  const hidePromo=()=>{{
    for(const a of document.querySelectorAll('a[href*="google.com/chrome"],a[href*="google.com/intl/"][href*="/chrome"]')){{
      if(a.closest('#search,#rso,#center_col'))continue;
      const box=a.closest('div[role="dialog"],div[aria-modal="true"],mobile-promo,upsell-dialog,.gb_Id,.gb_Jd,div[data-ogpc],div[class*="promo"],div[jsname][style*="position"],g-card')||a.parentElement;
      if(box&&box!==document.body&&!box.querySelector('#search,textarea[name="q"],input[name="q"]')){{
        box.style.setProperty('display','none','important');
      }}
    }}
  }};
  const st=document.createElement('style');
  st.textContent='mobile-promo,upsell-dialog,[data-ogpc],div[aria-label*="Chrome" i][role="dialog"]{{display:none!important}}';
  (document.documentElement||document.head).appendChild(st);
  if(document.readyState==='loading')document.addEventListener('DOMContentLoaded',hidePromo,{{once:true}});
  else hidePromo();
  new MutationObserver(hidePromo).observe(document.documentElement,{{childList:true,subtree:true}});
}}
}}catch{{}}}})();"#
    );
    let js_w: Vec<u16> = init_js.encode_utf16().chain(Some(0)).collect();
    let _ = core.AddScriptToExecuteOnDocumentCreated(PCWSTR(js_w.as_ptr()), None);
}

#[cfg(test)]
mod local_file_tests {
    use super::{allowed, permitted_file, Url};

    #[test]
    fn selected_file_opens_in_its_own_view() {
        let address = "file:///C:/test/preview%20page.html";
        let selected = Url::parse(address).unwrap();
        assert!(!allowed(address));
        assert!(!permitted_file(address, None));
        assert!(permitted_file(address, Some(&selected)));
        assert!(permitted_file(&format!("{address}#section"), Some(&selected)));
        assert!(!permitted_file("file:///C:/test/other.html", Some(&selected)));
    }
}

pub fn process_ids(env: &ICoreWebView2Environment) -> Result<Vec<u32>> {
    let env = env.cast::<ICoreWebView2Environment8>()?;
    unsafe {
        let list = env.GetProcessInfos()?;
        let mut count = 0;
        list.Count(&mut count)?;
        let mut pids = Vec::with_capacity(count as usize);
        for index in 0..count {
            let mut pid = 0;
            if list.GetValueAtIndex(index).and_then(|info| info.ProcessId(&mut pid)).is_ok() && pid > 0 {
                pids.push(pid as u32);
            }
        }
        Ok(pids)
    }
}


pub unsafe fn eval_editor(core: &ICoreWebView2, hwnd: HWND, script: &str) {
    let script: Vec<_> = script.encode_utf16().chain(Some(0)).collect();
    let done = ExecuteScriptCompletedHandler::create(Box::new(move |hr, raw| {
        if hr.is_ok() && !raw.is_empty() && raw != "null" {
            post(hwnd, Event::EditorResult(raw));
        }
        Ok(())
    }));
    let _ = core.ExecuteScript(PCWSTR(script.as_ptr()), Some(&done));
}

unsafe fn execute(core: &ICoreWebView2, script: &str) {
    let script: Vec<_> = script.encode_utf16().chain(Some(0)).collect();
    let _ = core.ExecuteScript(PCWSTR(script.as_ptr()), None::<&ICoreWebView2ExecuteScriptCompletedHandler>);
}
