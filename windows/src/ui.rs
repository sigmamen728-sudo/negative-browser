use windows::{core::{w,Interface,PCWSTR,PWSTR,Result},Win32::{Foundation::{HWND,RECT},UI::WindowsAndMessaging::{GetClientRect,GetWindow,IsZoomed,SetWindowPos,GW_CHILD,HWND_BOTTOM,SWP_NOACTIVATE,SWP_NOMOVE,SWP_NOSIZE}}};
use webview2_com::{Microsoft::Web::WebView2::Win32::*,*};
use crate::{post,Event};

#[derive(Clone, Copy, Default, Eq, PartialEq)]
pub enum UiLayout {
    #[default]
    Classic,
    Phi,
}

impl UiLayout {
    pub fn from_str(s: &str) -> Self {
        match s.trim() {
            "phi" | "basic" => Self::Phi,
            _ => Self::Classic,
        }
    }
    pub fn popup_top(self) -> i32 {
        match self {
            Self::Classic => 88,
            Self::Phi => 54,
        }
    }
}

pub struct Ui {pub shared:bool,pub extension_action:crate::extension_action::ExtensionAction,pub extension_popup:crate::extension_popup::ExtensionPopup,pub env:Option<ICoreWebView2Environment>,pub focus:bool,pub bookmarks:bool,pub sidebar:bool,pub layout_mode:UiLayout,pub hwnd:HWND, pub shell_hwnd:Option<HWND>, pub shell:Option<ICoreWebView2Controller>, pub full:bool, pub editor:bool, pub chromeless:bool, pub last:String, pub backdrop_mode:u8, pub backdrop_dark:bool}
impl Ui {
 pub unsafe fn new(hwnd:HWND)->Result<Self>{Ok(Self{shared:false,extension_action:Default::default(),extension_popup:Default::default(),env:None,focus:false,bookmarks:true,sidebar:true,layout_mode:UiLayout::Classic,hwnd,shell_hwnd:None,shell:None,full:true,editor:false,chromeless:false,last:String::new(),backdrop_mode:0,backdrop_dark:true})}
 pub unsafe fn capture_shell_hwnd(&mut self) {
     if self.shell_hwnd.is_none() {
         if let Ok(child) = GetWindow(self.hwnd, GW_CHILD) {
             if !child.0.is_null() {
                 self.shell_hwnd = Some(child);
             }
         }
     }
     self.send_shell_to_bottom();
 }
 pub unsafe fn send_shell_to_bottom(&self) {
     if let Some(sh) = self.shell_hwnd {
         let _ = SetWindowPos(sh, Some(HWND_BOTTOM), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
     }
 }
 pub unsafe fn set_backdrop(&mut self, mode: u8, dark: bool) {
     self.backdrop_mode = mode;
     self.backdrop_dark = dark;
     crate::apply_window_backdrop(self.hwnd, mode, dark);
     if let Some(ctrl) = &self.shell {
         if let Ok(c2) = ctrl.cast::<ICoreWebView2Controller2>() {
             let color = if mode > 0 {
                 COREWEBVIEW2_COLOR { A: 0, R: 0, G: 0, B: 0 }
             } else if dark {
                 COREWEBVIEW2_COLOR { A: 255, R: 20, G: 16, B: 19 }
             } else {
                 COREWEBVIEW2_COLOR { A: 255, R: 255, G: 250, B: 253 }
             };
             let _ = c2.SetDefaultBackgroundColor(color);
         }
     }
     self.extension_popup.set_backdrop(mode, dark);
 }
 pub unsafe fn layout(&self)->RECT{
 let mut rect=RECT::default();let _=GetClientRect(self.hwnd,&mut rect);
 let dpi=crate::compat::dpi_for_window(self.hwnd);
 // Leave a thin native resize border around all 4 edges when restored so WM_NCHITTEST works
 let pad=if self.chromeless || IsZoomed(self.hwnd).as_bool() { 0 } else { (3*dpi+48)/96 };
 rect.left += pad;
 rect.top += pad;
 rect.right = (rect.right - pad).max(rect.left + 1);
 rect.bottom = (rect.bottom - pad).max(rect.top + 1);
 // Dynamic 6-layout bounds (Classic, Phi/Basic, Stedding, Hyperspace 3D, Nebula, Void)
 let (sb_px, top_px, gap_px) = if self.chromeless {
     (0, 0, 0)
 } else {
     match self.layout_mode {
         UiLayout::Classic => (0, if self.focus { 42 } else if self.bookmarks { 122 } else { 90 }, 0),
         UiLayout::Phi => (if self.focus || !self.sidebar { 0 } else { 248 }, if self.focus { 46 } else if self.bookmarks { 82 } else { 54 }, 6),
     }
 };
 let sidebar_w = (sb_px * dpi + 48) / 96;
 let top = rect.top + (top_px * dpi + 48) / 96;
 let gap = (gap_px * dpi + 48) / 96;
 if let Some(c) = &self.shell {
     let mut chrome = rect;
     if !self.full && !self.editor {
         self.send_shell_to_bottom();
         if sidebar_w == 0 && gap == 0 {
             chrome.bottom = top;
         }
     }
     let _ = c.SetBounds(chrome);
 }
 rect.top = top;
 rect.left = (rect.left + sidebar_w + gap).min(rect.right.saturating_sub(1));
 rect.right = (rect.right - gap).max(rect.left + 1);
 rect.bottom = (rect.bottom - gap).max(rect.top + 1);
 if self.editor && !self.chromeless {
     self.send_shell_to_bottom();
     let left_w=(240*dpi+48)/96;
     let right_w=(260*dpi+48)/96;
     if rect.right - rect.left > left_w + right_w + 240 {
         rect.left += left_w;
         rect.right -= right_w;
     }
 }
 rect
 }
 pub unsafe fn open_extensions(&mut self) {
 self.extension_action.close();
 if let Some(env)=&self.env {
   match self.extension_popup.open(self.hwnd,env,self.shared,crate::extension_popup::Kind::Extensions) {
     Ok(())=>self.send("extpopup-sync"),
     Err(error)=>self.send(&format!("notice:Eklenti paneli açılamadı: {error}")),
   }
 }
 }
 pub unsafe fn close_menus(&mut self)->bool {
    use crate::extension_popup::Kind;
    if matches!(self.extension_popup.kind,Kind::BrowserMenu|Kind::BookmarksOverflow|Kind::Downloads|Kind::Shields|Kind::TabMenu { .. })&&self.extension_popup.visible_or_loading(){
        self.extension_popup.close();
        true
    }else{false}
 }
 pub unsafe fn shields_open(&self)->bool {
    self.extension_popup.kind==crate::extension_popup::Kind::Shields&&self.extension_popup.visible_or_loading()
 }
 pub unsafe fn toggle_shields_popup(&mut self) {
    use crate::extension_popup::Kind;
    self.extension_action.close();
    if self.extension_popup.kind==Kind::Shields&&self.close_menus(){return;}
    if let Some(env)=&self.env {
        match self.extension_popup.open(self.hwnd,env,self.shared,Kind::Shields) {
            Ok(())=>self.send("shields-sync"),
            Err(error)=>self.send(&format!("notice:Kalkanlar açılamadı. {error}")),
        }
    }
 }
 pub unsafe fn downloads_open(&self)->bool {
    self.extension_popup.kind==crate::extension_popup::Kind::Downloads&&self.extension_popup.visible_or_loading()
 }
 pub unsafe fn toggle_downloads_popup(&mut self) {
    use crate::extension_popup::Kind;
    self.extension_action.close();
    if self.extension_popup.kind==Kind::Downloads&&self.close_menus(){return;}
    self.open_downloads_popup();
 }
 pub unsafe fn open_downloads_popup(&mut self) {
    use crate::extension_popup::Kind;
    self.extension_action.close();
    if let Some(env)=&self.env {
        match self.extension_popup.open(self.hwnd,env,self.shared,Kind::Downloads) {
            Ok(())=>self.send("downloads-sync"),
            Err(error)=>self.send(&format!("notice:İndirmeler penceresi açılamadı. {error}")),
        }
    }
 }
 pub unsafe fn toggle_bookmarks_overflow(&mut self) {
    use crate::extension_popup::Kind;
    self.extension_action.close();
    if self.extension_popup.kind==Kind::BookmarksOverflow&&self.close_menus(){return;}
    if let Some(env)=&self.env {
        match self.extension_popup.open(self.hwnd,env,self.shared,Kind::BookmarksOverflow) {
            Ok(())=>self.send("bookmarks-more-sync"),
            Err(error)=>self.send(&format!("notice:Yer işaretleri menüsü açılamadı. {error}")),
        }
    }
 }
 pub unsafe fn toggle_browser_menu(&mut self) {
    use crate::extension_popup::Kind;
    self.extension_action.close();
    if self.extension_popup.kind==Kind::BrowserMenu&&self.close_menus(){return;}
    if let Some(env)=&self.env {
        match self.extension_popup.open(self.hwnd,env,self.shared,Kind::BrowserMenu) {
            Ok(())=>self.send("menu-sync"),
            Err(error)=>self.send(&format!("notice:Tarayıcı menüsü açılamadı. {error}")),
        }
    }
 }
 pub unsafe fn open_tab_menu(&mut self,id:u32,x:u32) {
    use crate::extension_popup::Kind;
    self.extension_action.close();
    if let Some(env)=&self.env {
        match self.extension_popup.open(self.hwnd,env,self.shared,Kind::TabMenu { id,x }) {
            Ok(())=>self.sync_popup(),
            Err(error)=>self.send(&format!("notice:Sekme menüsü açılamadı. {error}")),
        }
    }
 }
 pub unsafe fn statistics_open(&self)->bool {
    self.extension_popup.kind==crate::extension_popup::Kind::Statistics&&self.extension_popup.visible_or_loading()
 }
 pub unsafe fn toggle_statistics(&mut self) {
    use crate::extension_popup::Kind;
    if self.statistics_open() { self.extension_popup.close(); return; }
    self.extension_action.close();
    if let Some(env)=&self.env {
        match self.extension_popup.open(self.hwnd,env,self.shared,Kind::Statistics) {
            Ok(())=>self.sync_popup(),
            Err(error)=>self.send(&format!("notice:İstatistik penceresi açılamadı. {error}")),
        }
    }
 }
 pub unsafe fn sync_popup(&self) {
    use crate::extension_popup::Kind;
    self.send(match self.extension_popup.kind{Kind::Extensions=>"extpopup-sync",Kind::BrowserMenu=>"menu-sync",Kind::BookmarksOverflow=>"bookmarks-more-sync",Kind::Downloads=>"downloads-sync",Kind::Shields=>"shields-sync",Kind::Statistics=>"stats-sync",Kind::TabMenu { id, .. }=>{self.send(&format!("tab-menu-sync:{id}"));return;}});
 }
 pub unsafe fn send(&self,msg:&str){if let Some(c)=&self.shell{if let Ok(core)=c.CoreWebView2(){let wide:Vec<_>=msg.encode_utf16().chain(Some(0)).collect();let _=core.PostWebMessageAsString(PCWSTR(wide.as_ptr()));}}}
 pub unsafe fn focus_address(&self){if let Some(c)=&self.shell{let _=c.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);}self.send("focus");}
}
pub unsafe fn start(env:&ICoreWebView2Environment,hwnd:HWND,shared:bool)->Result<()>{
 let ready=CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |hr,ctrl|{
 if let Err(error)=hr{
   post(hwnd,Event::ShellFailure(shared,format!("{error}")));
   return Ok(());
 }
 if let Some(ctrl)=ctrl{let core=ctrl.CoreWebView2()?;let mut token=0;
 core.Settings()?.SetAreHostObjectsAllowed(false)?;
 let mut first=true; core.add_NavigationStarting(&NavigationStartingEventHandler::create(Box::new(move |_,a|{if let Some(a)=a{if first{first=false;}else{a.SetCancel(true)?;}}Ok(())})),&mut token)?;
 core.add_NewWindowRequested(&NewWindowRequestedEventHandler::create(Box::new(|_,a|{if let Some(a)=a{a.SetHandled(true)?;}Ok(())})),&mut token)?;
 core.add_WebMessageReceived(&WebMessageReceivedEventHandler::create(Box::new(move |_,a|{if let Some(a)=a{let mut p=PWSTR::null();a.Source(&mut p)?;if take_pwstr(p)=="about:blank"{a.TryGetWebMessageAsString(&mut p)?;post(hwnd,Event::Command(take_pwstr(p)));}}Ok(())})),&mut token)?;
 let lg = crate::liquid_glass::shader_bootstrap();
 let ve = crate::visual_editor::shell_bootstrap();
 let ci = crate::crab_intro::shell_bootstrap();
 let up = crate::updater::shell_bootstrap();
 let dl = crate::downloads_ui::shell_bootstrap();
 let html_str = format!(
     "{}{}{}{}{}{}{}{}{}",
     crate::ui_assets::SHELL_HTML,
     crate::ui_assets::BRAND_HTML,
     lg,
     ve,
     ci,
     up,
     dl,
     crate::ui_assets::ULTIMATE_HTML,
     crate::ui_assets::LAYOUT_HTML
 );
 let html:Vec<_>=html_str
     .replace("__LOCALIZATION__",crate::ui_assets::LOCALIZATION_HTML)
     .replace("__BROWSER_NAME__",crate::BRAND)
     .encode_utf16().chain(Some(0)).collect();
 core.NavigateToString(PCWSTR(html.as_ptr()))?;post(hwnd,Event::Chrome(ctrl));}Ok(())}));
 if shared {create_shell_controller(env,hwnd,&ready)}else{env.CreateCoreWebView2Controller(hwnd,&ready)}
}

pub unsafe fn create_shell_controller(
    env:&ICoreWebView2Environment,
    hwnd:HWND,
    handler:&ICoreWebView2CreateCoreWebView2ControllerCompletedHandler,
)->Result<()> {
    if cfg!(feature="clean-release") {
        let profiles=env.cast::<ICoreWebView2Environment10>();
        if let Ok(profiles)=profiles {
            let options=profiles.CreateCoreWebView2ControllerOptions()?;
            options.SetProfileName(w!("BrowserInterface"))?;
            return profiles.CreateCoreWebView2ControllerWithOptions(hwnd,&options,handler);
        }
        // Older runtimes use the isolated shell environment through the fallback startup path.
        return Err(profiles.unwrap_err());
    }
    env.CreateCoreWebView2Controller(hwnd,handler)
}


pub unsafe fn environment(hwnd:HWND,path:&std::path::Path)->Result<()>{
 use std::os::windows::ffi::OsStrExt;
 let path:Vec<_>=path.as_os_str().encode_wide().chain(Some(0)).collect();
 let cb=CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move|hr,env|{hr?;if let Some(env)=env{start(&env,hwnd,false)?;post(hwnd,Event::ShellEnvironment(env));}Ok(())}));
 CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(),PCWSTR(path.as_ptr()),None::<&ICoreWebView2EnvironmentOptions>,&cb)
}

