use crate::{post, Event};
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

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum Kind {
    #[default]
    Extensions,
    BrowserMenu,
    BookmarksOverflow,
    Downloads,
    Shields,
    Statistics,
    TabMenu { id: u32, x: u32 },
}

#[derive(Default)]
pub struct ExtensionPopup {
    pub kind: Kind,
    window: HWND,
    controller: Option<ICoreWebView2Controller>,
    ready: bool,
    wanted: bool,
    pub top_offset: i32,
    backdrop_mode: u8,
    backdrop_dark: bool,
}

impl ExtensionPopup {
    pub unsafe fn open(&mut self, owner: HWND, env: &ICoreWebView2Environment, shared: bool, kind: Kind) -> Result<()> {
        self.kind = kind;
        self.wanted = true;
        if self.ready {
            self.show(owner);
        } else if self.window.0.is_null() {
            let instance = GetModuleHandleW(None)?.into();
            let class = w!("NegativeExtensionPopup");
            let _ = RegisterClassW(&WNDCLASSW {
                hInstance: instance,
                lpfnWndProc: Some(window_proc),
                lpszClassName: class,
                hCursor: LoadCursorW(None, IDC_ARROW)?,
                hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                ..Default::default()
            });
            let scale = crate::compat::dpi_for_window(owner);
            self.window = CreateWindowExW(WS_EX_TOOLWINDOW, class, w!("Extensions"),
                WS_POPUP | WS_BORDER, 0, 0, 350 * scale / 96, 360 * scale / 96,
                Some(owner), None, Some(instance), None)?;
            let dark = self.backdrop_dark || self.backdrop_mode == 0;
            crate::apply_window_backdrop(self.window, self.backdrop_mode, dark);
            if let Err(error) = start(self.window, owner, env, shared) {
                let _ = DestroyWindow(self.window);
                self.window = HWND::default();
                self.wanted = false;
                return Err(error);
            }
        }
        Ok(())
    }

    pub unsafe fn visible_or_loading(&self) -> bool {
        self.wanted && (!self.ready || IsWindowVisible(self.window).as_bool())
    }

    pub unsafe fn close(&mut self) {
        self.wanted = false;
        if let Some(controller) = &self.controller {
            let _ = controller.SetIsVisible(false);
        }
        if !self.window.0.is_null() {
            let _ = ShowWindow(self.window, SW_HIDE);
        }
    }

    pub unsafe fn reset(&mut self) {
        self.close();
        if let Some(controller) = self.controller.take() {
            let _ = controller.Close();
        }
        if !self.window.0.is_null() {
            let _ = DestroyWindow(self.window);
        }
        *self = Self::default();
    }

    pub unsafe fn set_backdrop(&mut self, mode: u8, dark: bool) {
        self.backdrop_mode = mode;
        self.backdrop_dark = dark;
        if !self.window.0.is_null() {
            crate::apply_window_backdrop(self.window, mode, dark);
        }
        if let Some(controller) = &self.controller {
            if let Ok(c2) = controller.cast::<ICoreWebView2Controller2>() {
                let color = if mode > 0 {
                    COREWEBVIEW2_COLOR { A: 0, R: 0, G: 0, B: 0 }
                } else if dark {
                    COREWEBVIEW2_COLOR { A: 255, R: 32, G: 29, B: 37 }
                } else {
                    COREWEBVIEW2_COLOR { A: 255, R: 248, G: 244, B: 250 }
                };
                let _ = c2.SetDefaultBackgroundColor(color);
            }
        }
    }

    pub unsafe fn attach(&mut self, controller: ICoreWebView2Controller) {
        self.controller = Some(controller);
        self.set_backdrop(self.backdrop_mode, self.backdrop_dark);
    }

    pub unsafe fn ready(&mut self, owner: HWND) {
        self.ready = true;
        if self.wanted { self.show(owner); }
    }

    unsafe fn show(&self, owner: HWND) {
        let Some(controller) = &self.controller else { return };
        let mut client = RECT::default();
        if GetClientRect(owner, &mut client).is_err() { return; }
        let scale = crate::compat::dpi_for_window(owner);
        let (width,height)=match self.kind {
            Kind::Extensions=>(350,360),
            Kind::BrowserMenu=>(286,440),
            Kind::BookmarksOverflow=>(310,388),
            Kind::Downloads=>(372,410),
            Kind::Shields=>(340,415),
            Kind::Statistics=>(350,415),
            Kind::TabMenu { .. }=>(250,232),
        };
        let tab_menu=matches!(self.kind,Kind::TabMenu { .. });
        let base_top = if self.top_offset > 0 { self.top_offset } else { 88 };
        let top = match self.kind {
            Kind::TabMenu { .. } => 44,
            Kind::BookmarksOverflow => base_top + 32,
            _ => base_top,
        } * scale / 96;
        let right = match self.kind {
            Kind::Statistics => 47 * scale / 96,
            Kind::Downloads => 92 * scale / 96,
            Kind::Shields => 136 * scale / 96,
            _ => 8,
        };
        let width = (width * scale / 96).min(client.right.saturating_sub(right+4)).max(1);
        let height = (height * scale / 96).min(client.bottom.saturating_sub(top+6)).max(1);
        let max_x = (client.right - width - right).max(8);
        let x = match self.kind {
            Kind::TabMenu { x, .. } => (x as i32 * scale / 96).clamp(4, max_x.max(4)),
            _ => max_x.min((client.right - width - 8).max(8)),
        };
        let mut origin = POINT { x, y: top };
        let _ = ClientToScreen(owner, &mut origin);
        let _ = SetWindowPos(self.window, Some(HWND_TOP), origin.x, origin.y, width, height, SWP_NOACTIVATE);
        let mut popup_rect = RECT::default();
        let _ = GetClientRect(self.window, &mut popup_rect);
        let _ = controller.SetBounds(popup_rect);
        crate::compat::set_window_long_ptr(self.window, GWLP_USERDATA, isize::from(self.kind == Kind::Statistics));
        let _ = ShowWindow(self.window, if tab_menu { SW_SHOW } else { SW_SHOWNOACTIVATE });
        let _ = controller.SetIsVisible(true);
        if tab_menu {
            let _=controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
        }
        let _ = controller.NotifyParentWindowPositionChanged();
        let _ = UpdateWindow(self.window);
    }

    pub unsafe fn reposition_statistics(&self, owner: HWND) {
        if self.kind == Kind::Statistics && self.ready && self.visible_or_loading() { self.show(owner); }
    }

    pub unsafe fn send(&self, message: &str) {
        let Some(controller) = &self.controller else { return };
        if let Ok(core) = controller.CoreWebView2() {
            let wide: Vec<_> = message.encode_utf16().chain(Some(0)).collect();
            let _ = core.PostWebMessageAsString(PCWSTR(wide.as_ptr()));
        }
    }
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    if msg == WM_CLOSE || (msg == WM_ACTIVATE && (wp.0 & 0xffff) == WA_INACTIVE as usize
        && crate::compat::get_window_long_ptr(hwnd, GWLP_USERDATA) == 0) {
        let _ = ShowWindow(hwnd, SW_HIDE);
        return LRESULT(0);
    }
    DefWindowProcW(hwnd,msg,wp,lp)
}

unsafe fn start(window: HWND, owner: HWND, env: &ICoreWebView2Environment, shared: bool) -> Result<()> {
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |status, ctrl| {
        let result = (|| -> Result<()> {
        status?;
        let controller = ctrl.ok_or_else(Error::from_thread)?;
        if let Ok(appearance) = controller.cast::<ICoreWebView2Controller2>() {
            appearance.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 32, G: 29, B: 37 })?;
        }
        let mut bounds = RECT::default();
        GetClientRect(window, &mut bounds)?;
        controller.SetBoundsAndZoomFactor(bounds, 1.0)?;
        let core = controller.CoreWebView2()?;
        core.Settings()?.SetAreHostObjectsAllowed(false)?;
        let mut token = 0;
        let mut first = true;
        core.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                if first { first = false; } else { args.SetCancel(true)?; }
            }
            Ok(())
        })), &mut token)?;
        core.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(|_, args| {
            if let Some(args) = args { args.SetHandled(true)?; }
            Ok(())
        })), &mut token)?;
        core.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut source = PWSTR::null();
                args.Source(&mut source)?;
                if take_pwstr(source) == "about:blank" {
                    let mut message = PWSTR::null();
                    args.TryGetWebMessageAsString(&mut message)?;
                    post(owner, Event::Command(take_pwstr(message)));
                }
            }
            Ok(())
        })), &mut token)?;
        core.add_NavigationCompleted(&NavigationCompletedEventHandler::create(Box::new(move |_, args| {
            if let Some(args) = args {
                let mut success = windows::core::BOOL::default();
                args.IsSuccess(&mut success)?;
                if !success.as_bool() {
                    post(owner, Event::ExtensionPopupFailed("Eklenti paneli yüklenemedi.".into()));
                }
            }
            Ok(())
        })), &mut token)?;
        let html: Vec<_> = crate::ui_assets::EXTENSION_POPUP_HTML.replace("__LOCALIZATION__",crate::ui_assets::LOCALIZATION_HTML).encode_utf16().chain(Some(0)).collect();
        core.NavigateToString(PCWSTR(html.as_ptr()))?;
        post(owner, Event::ExtensionPopup(controller));
        Ok(())
        })();
        if let Err(error) = result {
            post(owner, Event::ExtensionPopupFailed(format!("Eklenti paneli açılamadı. {error}")));
        }
        Ok(())
    }));
    if shared {crate::ui::create_shell_controller(env,window,&handler)}else{env.CreateCoreWebView2Controller(window,&handler)}
}

