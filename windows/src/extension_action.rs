use crate::{post, Event};
use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{w, Error, Interface, PCWSTR, PWSTR, Result},
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM},
        Graphics::Gdi::{ClientToScreen, GetStockObject, HBRUSH, BLACK_BRUSH, UpdateWindow},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::*,
    },
};

#[derive(Default)]
pub struct ExtensionAction {
    window: HWND,
    controller: Option<ICoreWebView2Controller>,
}

impl ExtensionAction {
    pub unsafe fn open(&mut self, owner: HWND, env: &ICoreWebView2Environment, url: Url, name: &str) -> Result<()> {
        self.close();
        let instance = GetModuleHandleW(None)?.into();
        let class = w!("NegativeExtensionAction");
        let _ = RegisterClassW(&WNDCLASSW {
            hInstance: instance,
            lpfnWndProc: Some(window_proc),
            lpszClassName: class,
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
            ..Default::default()
        });
        let title = wide(name);
        self.window = CreateWindowExW(WS_EX_TOOLWINDOW, class, PCWSTR(title.as_ptr()),
            WS_POPUP | WS_CAPTION | WS_SYSMENU, 0, 0, 1, 1,
            Some(owner), None, Some(instance), None)?;
        crate::compat::set_window_long_ptr(self.window, GWLP_USERDATA, owner.0 as isize);
        place(self.window, owner, 380, 560);
        let dark = 1i32;
        let _ = crate::DwmSetWindowAttribute(self.window, 20, &dark, 4);
        if let Err(error) = start(self.window, owner, env, url, name.to_owned()) {
            self.close();
            return Err(error);
        }
        Ok(())
    }

    pub unsafe fn close(&mut self) {
        let window = std::mem::take(&mut self.window);
        if let Some(controller) = self.controller.take() { let _ = controller.Close(); }
        if !window.0.is_null() { let _ = DestroyWindow(window); }
    }

    pub fn is_open(&self) -> bool { !self.window.0.is_null() }

    pub fn is_current(&self, window: HWND) -> bool { self.window == window }

    pub unsafe fn attach(&mut self, window: HWND, controller: ICoreWebView2Controller) {
        if self.is_current(window) { self.controller = Some(controller); }
        else { let _ = controller.Close(); }
    }

    pub unsafe fn show(&self, owner: HWND, window: HWND, size: Option<(i32,i32)>) {
        if !self.is_current(window) { return; }
        let Some(controller) = &self.controller else { return };
        let (width,height)=size.unwrap_or((380,560));
        place(window, owner, width.clamp(330,490), height.clamp(170,560));
        let mut bounds = RECT::default();
        let _ = GetClientRect(window, &mut bounds);
        let _ = controller.SetBounds(bounds);
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        let _ = controller.SetIsVisible(true);
        let _ = controller.NotifyParentWindowPositionChanged();
        let _ = UpdateWindow(window);
    }
}

fn wide(text: &str) -> Vec<u16> { text.encode_utf16().chain(Some(0)).collect() }

unsafe fn place(window: HWND, owner: HWND, width: i32, height: i32) {
    let mut client = RECT::default();
    if GetClientRect(owner, &mut client).is_err() { return; }
    let dpi = crate::compat::dpi_for_window(owner).max(96);
    let top = 94 * dpi / 96;
    let width = (width*dpi/96).min(client.right.saturating_sub(16)).max(1);
    let height = ((height+32)*dpi/96).min(client.bottom.saturating_sub(top+8)).max(1);
    let mut origin = POINT { x: client.right-width-8, y: top };
    let _ = ClientToScreen(owner, &mut origin);
    let _ = SetWindowPos(window, Some(HWND_TOP), origin.x, origin.y, width, height, SWP_NOACTIVATE);
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CLOSE || (msg == WM_ACTIVATE && (wp.0 & 0xffff) == WA_INACTIVE as usize && IsWindowVisible(hwnd).as_bool()) {
        let owner = HWND(crate::compat::get_window_long_ptr(hwnd, GWLP_USERDATA) as *mut _);
        if !owner.0.is_null() { post(owner, Event::CloseExtensionAction(hwnd)); }
        return LRESULT(0);
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe fn start(window: HWND, owner: HWND, env: &ICoreWebView2Environment, url: Url, name: String) -> Result<()> {
    let id = url.host_str().unwrap_or_default().to_owned();
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |status, ready| {
        let result = (|| -> Result<()> {
            status?;
            let controller = ready.ok_or_else(Error::from_thread)?;
            let mut bounds = RECT::default();
            GetClientRect(window, &mut bounds)?;
            controller.SetBounds(bounds)?;
            let core = controller.CoreWebView2()?;
            let settings = core.Settings()?;
            settings.SetAreHostObjectsAllowed(false)?;
            settings.SetIsWebMessageEnabled(false)?;
            if let Ok(style) = controller.cast::<ICoreWebView2Controller2>() {
                style.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A:255,R:255,G:255,B:255 })?;
            }
            let mut token = 0;
            let extension = id.clone();
            core.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut value = PWSTR::null();
                    args.Uri(&mut value)?;
                    let address = take_pwstr(value);
                    if !crate::extension_pages::is_extension_url(&address, &extension) {
                        args.SetCancel(true)?;
                        let mut user = windows::core::BOOL::default();
                        args.IsUserInitiated(&mut user)?;
                        if user.as_bool() && Url::parse(&address).is_ok_and(|url|crate::policy::web_url(&url)) {
                            post(owner, Event::Command(format!("open {address}")));
                        }
                    }
                }
                Ok(())
            })), &mut token)?;
            let popup_id=id.clone();
            let popup_name=name.clone();
            core.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    args.SetHandled(true)?;
                    let mut value = PWSTR::null();
                    args.Uri(&mut value)?;
                    let address = take_pwstr(value);
                    let mut user = windows::core::BOOL::default();
                    args.IsUserInitiated(&mut user)?;
                    if user.as_bool() {
                        if let Ok(url)=Url::parse(&address){
                            if crate::policy::web_url(&url){
                                post(owner, Event::Command(format!("open {address}")));
                            }else if crate::extension_pages::is_extension_url(&address,&popup_id){
                                post(owner,Event::OpenExtension(crate::extension_pages::Entry{ url,popup:false },popup_name.clone()));
                            }
                        }
                    }
                }
                Ok(())
            })), &mut token)?;
            core.add_WindowCloseRequested(&WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
                post(owner, Event::CloseExtensionAction(window));
                Ok(())
            })), &mut token)?;
            controller.add_AcceleratorKeyPressed(&AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                if let Some(args)=args {
                    let mut key=0;
                    let mut kind=COREWEBVIEW2_KEY_EVENT_KIND::default();
                    args.VirtualKey(&mut key)?;
                    args.KeyEventKind(&mut kind)?;
                    if key==27&&kind==COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN {
                        args.SetHandled(true)?;
                        post(owner,Event::CloseExtensionAction(window));
                    }
                }
                Ok(())
            })), &mut token)?;
            core.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |sender,args| {
                let Some(args)=args else { return Ok(()) };
                let mut success=windows::core::BOOL::default();
                args.IsSuccess(&mut success)?;
                if !success.as_bool() {
                    let mut error=COREWEBVIEW2_WEB_ERROR_STATUS::default();
                    args.WebErrorStatus(&mut error)?;
                    if error!=COREWEBVIEW2_WEB_ERROR_STATUS_OPERATION_CANCELED {
                        post(owner,Event::ExtensionActionFailed(window));
                    }
                    return Ok(());
                }
                let measure=ExecuteScriptCompletedHandler::create(Box::new(move|_,value|{
                    let size=value.trim().strip_prefix('[').and_then(|contents|contents.strip_suffix(']'))
                        .and_then(|contents|contents.split_once(','))
                        .and_then(|(width,height)|Some((width.trim().parse().ok()?,height.trim().parse().ok()?)));
                    post(owner,Event::ShowExtensionAction(window,size));
                    Ok(())
                }));
                if let Some(core)=sender {
                    if core.ExecuteScript(w!("[Math.ceil(Math.max(document.documentElement.scrollWidth,document.body?.scrollWidth||0)+4),Math.ceil(Math.max(document.body?.offsetHeight||0,document.body?.scrollHeight||0)+10)]"),&measure).is_ok() {
                        return Ok(());
                    }
                }
                post(owner,Event::ShowExtensionAction(window,None));
                Ok(())
            })), &mut token)?;
            let address = wide(url.as_str());
            core.Navigate(PCWSTR(address.as_ptr()))?;
            post(owner, Event::AttachExtensionAction(window,controller));
            Ok(())
        })();
        if result.is_err() { post(owner,Event::ExtensionActionFailed(window)); }
        Ok(())
    }));
    if crate::private_session() {
        let env=env.cast::<ICoreWebView2Environment10>()?;
        let options=env.CreateCoreWebView2ControllerOptions()?;
        options.SetIsInPrivateModeEnabled(true)?;
        env.CreateCoreWebView2ControllerWithOptions(window,&options,&handler)
    } else {
        env.CreateCoreWebView2Controller(window,&handler)
    }
}

