use super::*;
use webview2_com::{CallDevToolsProtocolMethodCompletedHandler,Microsoft::Web::WebView2::Win32::*,take_pwstr};
use windows::core::{Interface,PCWSTR,PWSTR,BOOL};
use std::collections::HashSet;

#[derive(Default)]
pub struct Tools {pub host:Option<site_host::Host>,pub pending_host:Option<Receiver<std::io::Result<site_host::Host>>>,pub setup:Option<std::sync::mpsc::Receiver<String>>,pub pages:u64,pub total_load_ms:u128,pub local_candidate:Option<PathBuf>,pub store:Option<std::sync::mpsc::Receiver<std::result::Result<(PathBuf,String),String>>>,pub candidate:Option<PathBuf>,pub admin:Option<Page>,pub waiting:Vec<String>,pub keys:String,pub split:Option<u32>,pub locks:HashSet<u32>,pub history:Vec<(u64,ICoreWebView2DownloadOperation)>,pub detected_browsers:Vec<crate::import_data::DetectedBrowser>}
pub fn store_id(address: &str) -> Option<String> {
    let url = Url::parse(address.trim()).ok()?;
    if url.origin().ascii_serialization() != "https://chromewebstore.google.com" ||
        !url.path().starts_with("/detail/") {
        return None;
    }
    if !url.username().is_empty() || url.password().is_some() { return None; }
    let parts:Vec<_>=url.path().strip_prefix("/detail/")?.trim_end_matches('/').split('/').collect();
    let id=match parts.as_slice(){
        [id]=>*id,
        [slug,id] if !slug.is_empty()=>*id,
        _=>return None,
    };
    valid_extension_id(id).then(|| id.to_owned())
}
pub fn valid_extension_id(id: &str) -> bool {
    id.len()==32&&id.bytes().all(|v|(b'a'..=b'p').contains(&v))
}
pub(crate) fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
impl Browser {
 unsafe fn publish_host(&self, notice:&str){
     let mut data=url::form_urlencoded::Serializer::new(String::new());
     if let Some(host)=&self.tools.host {
         data.append_pair("local",&host.local);
         if host.has_tunnel(){data.append_pair("tunnel","1");}
         if let Some(public)=&host.public{data.append_pair("public",public);}
     }
     if self.tools.pending_host.is_some(){data.append_pair("pending","1");}
     data.append_pair("notice",notice);
     self.ui.send(&format!("host-state:{}",data.finish()));
 }
 pub unsafe fn arrange(&mut self){
 let mut left=self.bounds;let active=self.tabs[self.active].id;
 let right=self.tools.split.and_then(|id|self.tabs.iter().find(|t|t.id==id&&id!=active)).and_then(|t|t.page.as_ref());
 if let Some(page)=right{if self.overlay||self.ui.chromeless{page.hide()}else{let mut rect=left;left.right=(left.left+left.right)/2;rect.left=left.right+2;page.show(rect);}}
 if let Some(page)=self.tabs[self.active].page.as_ref(){if self.overlay{page.hide()}else{page.show(left)}}
 }
 pub unsafe fn extra(&mut self,op:&str,arg:&str)->bool{
 let id=arg.parse::<u32>().ok();let idx=id.and_then(|id|self.tabs.iter().position(|t|t.id==id)).unwrap_or(self.active);
 match op{
 "memory"=>{
     let core=self.tabs[idx].page.as_ref().map(|page|page.core.clone())
         .or_else(||self.ui.shell.as_ref().and_then(|controller|controller.CoreWebView2().ok()));
     if let Some(manager)=core.and_then(|core|core.cast::<ICoreWebView2_6>().ok()){
         let _=manager.OpenTaskManagerWindow();
     }
 }
 "extensions-startup"=>{
     if ["ExtensionSources","StorePackages","StoreIcons"].iter().any(|dir|self.profile.join(dir).is_dir()){
         post(self.ui.hwnd,Event::Command("extensions".into()));
     }
 }
 "menu-open"=>self.ui.toggle_browser_menu(),
 "bookmarks-more-open"=>self.ui.toggle_bookmarks_overflow(),
 "downloads-open"=>{
     self.ui.send(&format!("downloads-list:{}",self.downloads_snapshot_json()));
     self.ui.toggle_downloads_popup();
 }
 "downloads-state"=>{
     if self.ui.downloads_open()&&arg.len()<131_072{
         self.ui.extension_popup.send(&format!("downloads-state {arg}"));
     }
 }
 "downloads-all"=>{
     self.ui.extension_popup.close();
     self.ui.send("show-downloads");
 }
 "shields-open"=>self.ui.toggle_shields_popup(),
 "shields-state"=>{
     if self.ui.shields_open()&&arg.len()<65_536{
         self.ui.extension_popup.send(&format!("shields-state {arg}"));
     }
 }
 "shields-disabled"=>{
     crate::page_speed::set_disabled_hosts(arg);
 }
 "fingerprint"=>{
     let on = arg.trim() == "1";
     self.fingerprint_shield = on;
     for page in self.tabs.iter().filter_map(|t| t.page.as_ref()) {
         page.set_fingerprint_shield(on);
     }
 }
 "brave-act"=>{
     self.ui.send(&format!("brave-act:{arg}"));
 }
 "import-scan"=>{
     let list = crate::import_data::scan_browsers();
     let json = crate::import_data::browsers_to_json(&list);
     self.tools.detected_browsers = list;
     self.ui.send(&format!("import-browsers:{json}"));
 }
 "import-run"=>{
     let mut parts = arg.split_whitespace();
     let id = parts.next().unwrap_or("");
     let want_bm = parts.next().unwrap_or("1") == "1";
     let want_hist = parts.next().unwrap_or("1") == "1";
     let want_ext = parts.next().unwrap_or("1") == "1";
     if let Some(browser) = self.tools.detected_browsers.iter().find(|b| b.id == id).cloned() {
         let res = crate::import_data::run_import(&browser, &self.profile, want_bm, want_hist, want_ext);
         let ext_count = res.extension_dirs.len();
         for dir in &res.extension_dirs {
             post(self.ui.hwnd, Event::Command(format!("extadd {}", dir.display())));
         }
         let json = crate::import_data::import_result_to_json(&res, ext_count);
         self.ui.send(&format!("import-done:{json}"));
     } else {
         self.ui.send("notice:Tarayıcı profili bulunamadı.");
     }
 }
 "import-bookmarks-file"=>{
     use windows::Win32::UI::Controls::Dialogs::*;
     let mut buffer = vec![0u16; 32768];
     let filter = wide("Yer işaretleri HTML\0*.html;*.htm\0Tüm dosyalar\0*.*\0\0");
     let mut dlg = OPENFILENAMEW {
         lStructSize: size_of::<OPENFILENAMEW>() as u32,
         hwndOwner: self.ui.hwnd,
         lpstrFile: PWSTR(buffer.as_mut_ptr()),
         nMaxFile: buffer.len() as u32,
         lpstrFilter: PCWSTR(filter.as_ptr()),
         Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
         ..Default::default()
     };
     if GetOpenFileNameW(&mut dlg).as_bool() {
         let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
         let path = PathBuf::from(String::from_utf16_lossy(&buffer[..end]));
         let bookmarks = crate::import_data::parse_bookmarks_html(&path);
         let res = crate::import_data::ImportResult {
             browser_name: "HTML".into(),
             bookmarks,
             history: Vec::new(),
             extension_dirs: Vec::new(),
             account_email: String::new(),
             account_name: String::new(),
         };
         let json = crate::import_data::import_result_to_json(&res, 0);
         self.ui.send(&format!("import-done:{json}"));
     }
 }
 "import-passwords-csv"=>{
     use windows::Win32::UI::Controls::Dialogs::*;
     let mut buffer = vec![0u16; 32768];
     let filter = wide("Şifre CSV dosyası\0*.csv\0Tüm dosyalar\0*.*\0\0");
     let mut dlg = OPENFILENAMEW {
         lStructSize: size_of::<OPENFILENAMEW>() as u32,
         hwndOwner: self.ui.hwnd,
         lpstrFile: PWSTR(buffer.as_mut_ptr()),
         nMaxFile: buffer.len() as u32,
         lpstrFilter: PCWSTR(filter.as_ptr()),
         Flags: OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
         ..Default::default()
     };
     if GetOpenFileNameW(&mut dlg).as_bool() {
         let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
         let path = PathBuf::from(String::from_utf16_lossy(&buffer[..end]));
         let json = crate::import_data::parse_passwords_csv(&path);
         self.ui.send(&format!("import-passwords:{json}"));
     }
 }
 "win-close"=>{let _=PostMessageW(Some(self.ui.hwnd),WM_CLOSE,WPARAM(0),LPARAM(0));}
 "win-min"=>{let _=PostMessageW(Some(self.ui.hwnd),WM_SYSCOMMAND,WPARAM(SC_MINIMIZE as usize),LPARAM(0));}
 "win-max"=>{
     if self.fullscreen.is_some() {
         self.set_fullscreen(false);
     } else {
         let cmd = if IsZoomed(self.ui.hwnd).as_bool() { SC_RESTORE } else { SC_MAXIMIZE };
         let _ = PostMessageW(Some(self.ui.hwnd), WM_SYSCOMMAND, WPARAM(cmd as usize), LPARAM(0));
     }
 }
 "win-drag"=>{let _=ReleaseCapture();let _=PostMessageW(Some(self.ui.hwnd),WM_NCLBUTTONDOWN,WPARAM(HTCAPTION as usize),LPARAM(0));}
 "backdrop"=>{
     let mut parts = arg.split_whitespace();
     let mode = match parts.next().unwrap_or("classic") {
         "mica-alt" => 3u8,
         "liquid" | "acrylic" => 2u8,
         "fluent" | "mica" => 1u8,
         _ => 0u8,
     };
     let dark = parts.next().unwrap_or("1") != "0";
     self.ui.set_backdrop(mode, dark);
 }
 "host-status"=>self.publish_host(""),
 "password-autosave"=>{
     let enabled=arg=="1"&&!private_session();
     if enabled!=self.password_autosave{
         self.password_autosave=enabled;
         for page in self.tabs.iter().filter_map(|tab|tab.page.as_ref()){
             page.set_password_autosave(enabled);
         }
     }
 }
 "host-pick"=>{
     use windows::Win32::{System::Com::{CoCreateInstance,CLSCTX_INPROC_SERVER},UI::Shell::*};
     let selected=(||->windows::core::Result<String>{
         let dialog:IFileOpenDialog=CoCreateInstance(&FileOpenDialog,None,CLSCTX_INPROC_SERVER)?;
         dialog.SetOptions(dialog.GetOptions()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)?;
         dialog.Show(Some(self.ui.hwnd))?;
         Ok(take_pwstr(dialog.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?))
     })();
     if let Ok(path)=selected{self.ui.send(&format!("host-folder:{path}"));}
 }
 "host-start"=>{
     if self.tools.host.is_none()&&self.tools.pending_host.is_none(){
         let path=PathBuf::from(arg.trim().trim_matches('"'));
         let (tx,rx)=mpsc::channel();
         self.tools.pending_host=Some(rx);
         std::thread::spawn(move||{let _=tx.send(site_host::Host::start(&path));});
         SetTimer(Some(self.ui.hwnd),43,300,None);
         self.publish_host("Site hazırlanıyor…");
     }
 }
 "host-public"=>{
     if let Some(host)=&mut self.tools.host{
         let message=match host.publish(){
             Ok(())=>"Public bağlantı hazırlanıyor…".into(),
             Err(error)=>error.to_string(),
         };
         if host.has_tunnel(){SetTimer(Some(self.ui.hwnd),43,300,None);}
         self.publish_host(&message);
     }
 }
 "host-stop-public"=>{
     if let Some(host)=&mut self.tools.host{host.close_public();}
     let _=KillTimer(Some(self.ui.hwnd),43);
     self.publish_host("Public yayın durduruldu.");
 }
 "host-stop"=>{
     self.tools.pending_host=None;
     self.tools.host=None;
     let _=KillTimer(Some(self.ui.hwnd),43);
     self.publish_host("Site durduruldu.");
 }
 "host-poll"=>{
     use std::sync::mpsc::TryRecvError;
     if let Some(result)=self.tools.pending_host.as_ref().and_then(|rx|match rx.try_recv(){
         Ok(result)=>Some(result),
         Err(TryRecvError::Disconnected)=>Some(Err(std::io::Error::other("Site hazırlanamadı."))),
         Err(TryRecvError::Empty)=>None,
     }){
         self.tools.pending_host=None;
         let message=match result{
             Ok(host)=>{self.tools.host=Some(host);"Yerel site açık.".into()}
             Err(error)=>error.to_string(),
         };
         let _=KillTimer(Some(self.ui.hwnd),43);
         self.publish_host(&message);
     }
     if let Some(status)=self.tools.host.as_mut().and_then(site_host::Host::poll){
         self.publish_host(status);
     }
     if self.tools.pending_host.is_none()&&!self.tools.host.as_ref().is_some_and(site_host::Host::has_tunnel){
         let _=KillTimer(Some(self.ui.hwnd),43);
     }
 }
 "open-file"=>self.open_local_file(),
 "home"=>self.show_home(),
 "find-page"=>{
     if let (Some(page),Some(env))=(&self.tabs[self.active].page,&self.env){
         let result=(||->windows::core::Result<()>{
             let find=page.core.cast::<ICoreWebView2_28>()?.Find()?;
             let options=env.cast::<ICoreWebView2Environment15>()?.CreateFindOptions()?;
             options.SetSuppressDefaultFindDialog(false)?;
             find.Start(&options,&webview2_com::FindStartCompletedHandler::create(Box::new(|_|Ok(()))))
         })();
         if result.is_err(){self.ui.send("notice:Sayfada aramak için Ctrl+F kullan.");}
     }
 }
 "session-save" if !private_session()=>{
     if let Some(url)=session_address(arg){
         let temporary=self.profile.join(format!("last-page.{}.tmp",std::process::id()));
         if std::fs::write(&temporary,url.as_str()).is_ok(){
             let _=std::fs::rename(temporary,self.profile.join("last-page"));
         }
     }
 }
 "session-restore" if !private_session()=>{
     if self.tabs.len()==1&&self.tabs[0].url.is_empty()&&self.tabs[0].target.is_none(){
         let saved=std::fs::read_to_string(self.profile.join("last-page")).ok();
         if let Some(url)=saved.as_deref().and_then(session_address).or_else(||session_address(arg)){
             self.go(url);
         }
     }
 }
 "jump-config"=>{
     if let Some((history,locale))=arg.split_once(' '){
         if matches!(history,"0"|"1")&&matches!(locale,"tr"|"en"|"ru"|"de"|"fr"|"es"|"it"){
             self.configure_jump_list(history=="1",locale.to_owned());
         }
     }
 }
 "jump-history"=>{if let Some(worker)=&self.jump_worker {
     if matches!(arg,"0"|"1"){worker.send(jump_list::Change::History(arg=="1"));}
 }}
 "jump-clear"=>{self.jump_pending.clear();if let Some(worker)=&self.jump_worker {worker.send(jump_list::Change::Clear);}}
 "tab-menu-open"=>{
     if let Some((id,x))=arg.split_once(' '){
         if let (Ok(id),Ok(x))=(id.parse::<u32>(),x.parse::<u32>()){
             if x<=16384&&self.tabs.iter().any(|tab|tab.id==id){self.ui.open_tab_menu(id,x);}
         }
     }
 }
 "tab-menu-state"=>{
     if matches!(self.ui.extension_popup.kind,crate::extension_popup::Kind::TabMenu { .. })&&arg.len()<4096{
         self.ui.extension_popup.send(&format!("tab-menu-state {arg}"));
     }
 }
 "tab-menu-item"=>{
     if let (crate::extension_popup::Kind::TabMenu {id,..},Some((target,action)))=
         (self.ui.extension_popup.kind,arg.split_once(' ')) {
         if target.parse::<u32>().ok()==Some(id)&&self.ui.extension_popup.visible_or_loading()
             &&matches!(action,"duplicate"|"pin"|"wake"|"sleep"|"exclude"|"close")
             &&self.tabs.iter().any(|tab|tab.id==id) {
             self.ui.extension_popup.close();
             post(self.ui.hwnd,Event::Command(format!("{action} {id}")));
         }
     }
 }
 "stats-open"=>{
     self.ui.toggle_statistics();
     if self.ui.statistics_open(){self.publish_memory();self.sample_memory();}
 }
 "stats-state"=>{
     if self.ui.statistics_open()&&arg.len()<32768 {
         self.ui.extension_popup.send(&format!("stats-state {arg}"));
     }
 }
 "navtiming"=>{
     let tab=&self.tabs[self.active];
     let Some((id,epoch))=arg.split_once(' ') else{return true};
     if id.parse::<u32>().ok()!=Some(tab.id)||epoch.parse::<u64>().ok()!=Some(tab.stats_epoch)
         ||tab.navigation.is_some()||tab.load_ms.is_none()||!self.ui.statistics_open(){return true;}
     if let Some(page)=&tab.page {
         let hwnd=self.ui.hwnd;
         let (id,epoch)=(tab.id,tab.stats_epoch);
         let cb=CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move|hr,response|{
             post(hwnd,Event::ToolResult(format!("result:navtiming-{epoch}:{id}:{}",if hr.is_ok(){response}else{"{}".into()})));
             Ok(())
         }));
         let params=crate::ui_assets::NAVIGATION_TIMING_JSON;
         let _=page.core.CallDevToolsProtocolMethod(windows::core::w!("Runtime.evaluate"),PCWSTR(wide(params).as_ptr()),&cb);
     }
 }
 "menu-state"=>{
     if matches!(self.ui.extension_popup.kind,crate::extension_popup::Kind::BrowserMenu|crate::extension_popup::Kind::BookmarksOverflow)&&arg.len()<131_072{
         self.ui.extension_popup.send(&format!("menu-state {arg}"));
     }
 }
 "menu-item"=>{
     if matches!(self.ui.extension_popup.kind,crate::extension_popup::Kind::BrowserMenu|crate::extension_popup::Kind::BookmarksOverflow)
        &&arg.parse::<usize>().is_ok_and(|index|index<500){
         self.ui.extension_popup.close();
         self.ui.send(&format!("menu-select:{arg}"));
     }
 }
 "extpopup-open"=>{self.ui.open_extensions();}
 "extpopup-close"=>{self.ui.extension_popup.close();}
 "extpopup-ready"=>{self.ui.extension_popup.ready(self.ui.hwnd);self.ui.sync_popup();}
 "extpopup-state"=>{if self.ui.extension_popup.kind==crate::extension_popup::Kind::Extensions&&arg.len()<2_000_000{self.ui.extension_popup.send(&format!("extpopup-state {arg}"));}}
 "extpopup-pin"=>{self.ui.send(&format!("extpopup-pin:{arg}"));}
 "extpopup-manage"=>{self.ui.extension_popup.close();self.ui.send("extpopup-manage");}
 "extpopup-cancel"=>{
     self.tools.candidate=None;
     self.tools.local_candidate=None;
     self.ui.send("extstatus:");
 }
 "quit"=>{let _=PostMessageW(Some(self.ui.hwnd),WM_CLOSE,WPARAM(0),LPARAM(0));}
 "profiles-list"=>{
     if !private_session(){
         let root=profile_directory(&self.launch_profile);
         let mut data=url::form_urlencoded::Serializer::new(String::new());
         if let Ok(entries)=std::fs::read_dir(root){
             let mut names:Vec<_>=entries.flatten().filter(|entry|entry.file_type().is_ok_and(|kind|kind.is_dir()))
                 .filter_map(|entry|entry.file_name().into_string().ok())
                 .filter_map(|name|name.strip_prefix("profile-").and_then(profile_name)).collect();
             names.sort_unstable();
             for name in names.into_iter().take(100){data.append_pair("p",&name);}
         }
         self.ui.send(&format!("profiles:{}",data.finish()));
     }
 }
 "profile-open"=>{
     if !private_session(){
         let Some(name)=profile_name(arg) else{
             self.ui.send("profiles-status:Profil adı 1–32 harf, rakam veya kısa çizgi içermeli.");
             return true;
         };
         let path=profile_directory(&self.launch_profile).join(format!("profile-{name}"));
         let result=(||->std::io::Result<()>{
             std::fs::create_dir_all(&path)?;
             std::process::Command::new(std::env::current_exe()?).arg("--profile").arg(path).spawn()?;
             Ok(())
         })();
         match result {
             Ok(())=>{self.ui.send("profiles-status:Profil ayrı bir pencerede açıldı.");self.extra("profiles-list","");}
             Err(error)=>self.ui.send(&format!("profiles-status:Profil açılamadı. {error}")),
         }
     }
 }
 "tab-deduplicate"=>{
     let mut seen=HashSet::new();
     for (index,tab) in self.tabs.iter().enumerate(){
         if (index==self.active||tab.keep||self.tools.locks.contains(&tab.id)||self.tools.split==Some(tab.id)
             ||tab.downloads.iter().any(download_in_progress))&&session_address(&tab.url).is_some(){
             seen.insert(tab.url.clone());
         }
     }
     let mut close=Vec::new();
     for (index,tab) in self.tabs.iter().enumerate(){
         if index!=self.active&&!tab.keep&&!self.tools.locks.contains(&tab.id)&&self.tools.split!=Some(tab.id)
             &&!tab.downloads.iter().any(download_in_progress)&&session_address(&tab.url).is_some()
             &&!seen.insert(tab.url.clone()){close.push(index);}
     }
     let count=close.len();
     for index in close.into_iter().rev(){self.close(index);}
     self.ui.send(&format!("notice:{count} yinelenen sekme kapatıldı."));
 }
 "window"=>{if let Ok(exe)=std::env::current_exe(){
     let mut command=std::process::Command::new(exe);
     command.arg("--profile").arg(&self.launch_profile);
     if arg=="private"||crate::private_session(){command.arg("--private");}
     if let Err(error)=command.spawn(){self.ui.send(&format!("notice:Pencere açılamadı. {error}"));}
 }}
 "setup"=>{let (shortcut,default_browser)=arg.split_once(' ').unwrap_or_default();if (shortcut=="1"||default_browser=="1")&&self.tools.setup.is_none(){self.tools.setup=Some(crate::setup::apply(shortcut=="1",default_browser=="1"));SetTimer(Some(self.ui.hwnd),42,150,None);}}
 "setuppoll"=>{if let Some(message)=self.tools.setup.as_ref().and_then(|rx|rx.try_recv().ok()){self.tools.setup=None;let _=KillTimer(Some(self.ui.hwnd),42);self.ui.send(&format!("notice:{message}"));}}
 "tabgo"=>{if let Some((tab,query))=arg.split_once(' '){if tab.parse::<u32>().ok()==Some(self.tabs[self.active].id){let q=query.trim();if q.eq_ignore_ascii_case("negative://settings")||q.eq_ignore_ascii_case("negative://ayarlar"){let t=&mut self.tabs[self.active];if let Some(p)=t.page.take(){p.hide();}t.url="negative://settings".to_owned();t.title="Ayarlar".to_owned();}else if let Ok(url)=crate::policy::destination_with_engine(query,self.search_engine){self.go(url);}}}}
 "extprepare"=>{
     self.tools.local_candidate=None;
     let mut folder=PathBuf::from(arg.trim().trim_matches('"'));
     if folder.file_name().is_some_and(|n|n=="manifest.json"){folder.pop();}
     if folder.is_absolute()&&folder.join("manifest.json").is_file(){
         self.ui.send(&format!("localoffer:{}",folder.display()));
         self.tools.local_candidate=Some(folder);
     }else{self.ui.send("extstatus:manifest.json bulunamadı. Eklenti klasörünü veya manifest.json dosyasını seçin.");}
 }
 "extapprove"=>{if let Some(path)=self.tools.local_candidate.take(){self.ui.send("extstatus:Yükleniyor…");post(self.ui.hwnd,Event::Command(format!("extadd {}",path.display())));}}
 "store-remove-offer"=>{
     if let Some(id)=store_id(arg){
         self.ui.open_extensions();
         self.ui.send(&format!("removeoffer:{id}"));
     }
 }
 "storefetch"=>{
 if self.tools.store.is_some(){self.ui.send("extstatus:İndirme sürüyor.");return true;}
 let Some(id)=store_id(arg)else{self.ui.send("extstatus:Chrome Web Mağazası eklenti ayrıntı bağlantısını girin.");return true};
 self.ui.open_extensions();
 let icons=crate::extension_icons::directory(&self.profile);
 let base=self.profile.join("StorePackages");let (tx,rx)=std::sync::mpsc::channel();self.tools.store=Some(rx);self.tools.candidate=None;
 SetTimer(Some(self.ui.hwnd),41,150,None);self.ui.send("extstatus:Paket indiriliyor ve imzası doğrulanıyor…");
 std::thread::spawn(move||{
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
 let folder=base.join(format!("{id}-{stamp}"));
 let result=crate::store_fetch::fetch_and_unpack(&id,&folder,&icons);
 let _=tx.send(result);});}
 "storepoll"=>{let res=self.tools.store.as_ref().and_then(|rx|rx.try_recv().ok());if let Some(result)=res{let _=KillTimer(Some(self.ui.hwnd),41);self.tools.store=None;match result{Ok((path,summary))=>{self.tools.candidate=None;self.ui.send(&format!("extstatus:Yükleniyor: {summary}…"));post(self.ui.hwnd,Event::Command(format!("extadd {}",path.display())));},Err(err)=>self.ui.send(&format!("extstatus:Paket alınamadı: {err}"))}}}
 "crx-url"=>{
 if self.tools.store.is_some(){self.ui.send("extstatus:İndirme sürüyor.");return true;}
 let url=arg.trim().to_owned();
 if !url.starts_with("https://")&&!url.starts_with("http://"){return true;}
 self.ui.open_extensions();
 let icons=crate::extension_icons::directory(&self.profile);
 let base=self.profile.join("StorePackages");let (tx,rx)=std::sync::mpsc::channel();self.tools.store=Some(rx);self.tools.candidate=None;
 SetTimer(Some(self.ui.hwnd),41,150,None);self.ui.send("extstatus:Eklenti paketi indiriliyor ve kuruluyor…");
 std::thread::spawn(move||{
 let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
 let folder=base.join(format!("crx-{stamp}"));
 let result=crate::store_fetch::fetch_crx_url(&url,&folder,&icons);
 let _=tx.send(result);});}
 "storeinstall"=>{if let Some(path)=self.tools.candidate.take(){self.ui.send("extstatus:Yükleniyor…");post(self.ui.hwnd,Event::Command(format!("extadd {}",path.display())));}}
 "extpick"=>{use windows::Win32::UI::Controls::Dialogs::*;let mut buffer=vec![0u16;32768];let filter=wide("Eklenti manifesti\\0manifest.json\\0\\0");let mut dlg=OPENFILENAMEW{lStructSize:size_of::<OPENFILENAMEW>() as u32,hwndOwner:self.ui.hwnd,lpstrFile:PWSTR(buffer.as_mut_ptr()),nMaxFile:buffer.len() as u32,lpstrFilter:PCWSTR(filter.as_ptr()),Flags:OFN_FILEMUSTEXIST|OFN_PATHMUSTEXIST|OFN_NOCHANGEDIR|OFN_EXPLORER,..Default::default()};if GetOpenFileNameW(&mut dlg).as_bool(){let end=buffer.iter().position(|&c|c==0).unwrap_or(buffer.len());post(self.ui.hwnd,Event::Command(format!("extprepare {}",String::from_utf16_lossy(&buffer[..end]))));}}
 "bindings"=>self.tools.keys=arg.chars().filter(char::is_ascii_alphabetic).take(26).collect(),
 "permission"|"extensions"|"extadd"|"exttoggle"|"extremove"|"extopen"=>{
 let hwnd=self.ui.hwnd;let page=self.tabs[self.active].page.as_ref().or_else(|| if op=="permission"{None}else{self.tools.admin.as_ref().or_else(||self.tabs.iter().find_map(|t|t.page.as_ref()))});
 let Some(page)=page else{
 if op=="permission"{self.ui.send("notice:Site izinleri için bir sayfa açın.");return true;}
 let first=self.tools.waiting.is_empty(); self.tools.waiting.push(format!("{op} {arg}"));
 if first{let result=if let Some(env)=&self.env{web::start_page(env,hwnd,0,None)}else if self.env_pending{Ok(())}else{self.env_pending=true;web::start_environment(hwnd,&self.profile,self.standalone_runtime.as_deref())};
 if let Err(err)=result{self.env_pending=false;self.tools.waiting.clear();self.ui.send(&format!("extstatus:Profil açılamadı: {err}"));}}return true;};
 let result=(||->windows::core::Result<()>{
 let profile=page.core.cast::<ICoreWebView2_13>()?.Profile()?;
 if op=="permission"{let (kind,mode)=arg.split_once(' ').unwrap_or(("",""));let k=match kind{"camera"=>COREWEBVIEW2_PERMISSION_KIND_CAMERA,"mic"=>COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,"geo"=>COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,_=>COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS};
 let Some(origin)=Url::parse(&self.tabs[self.active].url).ok().map(|u|u.origin().ascii_serialization()) else{return Ok(())};
 return profile.cast::<ICoreWebView2Profile4>()?.SetPermissionState(k,PCWSTR(wide(&origin).as_ptr()),if mode=="deny"{COREWEBVIEW2_PERMISSION_STATE_DENY}else{COREWEBVIEW2_PERMISSION_STATE_DEFAULT},&webview2_com::SetPermissionStateCompletedHandler::create(Box::new(move|hr|{post(hwnd,Event::ToolResult(format!("notice:{}",if hr.is_ok(){"İzin güncellendi"}else{"İzin güncellenemedi"})));Ok(())})))}
 let ext=profile.cast::<ICoreWebView2Profile7>()?;
 if op=="extadd"{
 let mut folder=PathBuf::from(arg.trim().trim_matches('"'));
 if folder.file_name().is_some_and(|n|n=="manifest.json"){folder.pop();}
 if !folder.is_absolute()||!folder.join("manifest.json").is_file(){self.ui.send("extstatus:manifest.json bulunamadı. ZIP arşivini çıkarıp manifest.json içeren klasörü seçin.");return Ok(());}
 let install_profile=self.profile.clone();let install_folder=folder.clone();
 return ext.AddBrowserExtension(PCWSTR(wide(&folder.to_string_lossy()).as_ptr()),&webview2_com::ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move|hr,extension|{
 match hr{Ok(())=>{let mut name=PWSTR::null();let label=extension.and_then(|e| {
 let mut id=PWSTR::null();
 if e.Id(&mut id).is_ok(){
     let id=take_pwstr(id);
     crate::extension_icons::record(&install_profile,&install_folder,&id);
     crate::extension_pages::remember(&install_profile,&id,&install_folder);
     if crate::extension_pages::has_action(&install_folder) {
         post(hwnd,Event::ToolResult(format!("ext-auto-pin:{id}")));
     }
     if let Some(theme_json)=crate::extension_pages::extract_theme_from_folder(&install_folder) {
         post(hwnd,Event::ToolResult(format!("ext-theme:{theme_json}")));
     }
 }
 e.Name(&mut name).ok().map(|_|take_pwstr(name))
 }).unwrap_or_default();post(hwnd,Event::ToolResult(format!("extstatus:Yüklendi: {label}")));post(hwnd,Event::Command("extensions".into()));},Err(err)=>post(hwnd,Event::ToolResult(format!("extstatus:Eklenti yüklenemedi: {err}")))}Ok(())})))}
 if op=="extopen" {
     let id=arg.to_string();
     let current_profile=self.profile.clone();
     return ext.GetBrowserExtensions(&webview2_com::ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move|status,list|{
         status?;
         if let Some(list)=list {
             let mut count=0;
             list.Count(&mut count)?;
             for index in 0..count {
                 let item=list.GetValueAtIndex(index)?;
                 let mut key=PWSTR::null();
                 item.Id(&mut key)?;
                 if take_pwstr(key)!=id {continue;}
                 let mut enabled=BOOL::default();
                 item.IsEnabled(&mut enabled)?;
                 let message=if !enabled.as_bool() {
                     "Eklenti devre dışı."
                 } else if let Some(url)=crate::extension_pages::resolve(&current_profile,&id) {
                     let name=item.Name(&mut key).ok().map(|_|take_pwstr(key))
                         .filter(|name|!name.is_empty()).unwrap_or_else(||"Eklenti".to_owned());
                     post(hwnd,Event::OpenExtension(url,name));
                     return Ok(());
                 } else {
                     "Bu eklenti açılabilir bir pencere veya ayar sayfası sunmuyor."
                 };
                 post(hwnd,Event::Command("extpopup-open".into()));
                 post(hwnd,Event::ToolResult(format!("extstatus:{message}")));
                 return Ok(());
             }
         }
         post(hwnd,Event::ToolResult("extstatus:Eklenti bulunamadı.".into()));
         Ok(())
     })));
 }
 let icon_profile=self.profile.clone();
 let worker=self.background.as_ref().filter(|_|self.background_enabled).map(|worker|worker.queue());
 let remove=op=="extremove";let target=if op=="exttoggle"||remove{Some(arg.to_string())}else{None};
 ext.GetBrowserExtensions(&webview2_com::ProfileGetBrowserExtensionsCompletedHandler::create(Box::new(move|hr,list|{hr?;if let Some(list)=list{let mut n=0;list.Count(&mut n)?;let mut entries=Vec::with_capacity(n as usize);for i in 0..n{let e=list.GetValueAtIndex(i)?;let mut p=PWSTR::null();e.Id(&mut p)?;let id=take_pwstr(p);
 if matches!(id.as_str(),"dgiklkfkllikcanfonkcabmbdfmgleag"|"mhjfbmdgcfjbbpaeojofohoefgiehjai"){continue;}
 e.Name(&mut p)?;let name=take_pwstr(p);let mut enabled=BOOL::default();e.IsEnabled(&mut enabled)?;
 if remove&&target.as_ref()==Some(&id){e.Remove(&webview2_com::BrowserExtensionRemoveCompletedHandler::create(Box::new(move|hr|{
     let message=match hr {Ok(())=>"Eklenti kaldırıldı.".into(),Err(error)=>format!("Eklenti kaldırılamadı: {error}")};
     post(hwnd,Event::ToolResult(format!("extstatus:{message}")));
     post(hwnd,Event::Command("extensions".into()));Ok(())})))?;}else if target.as_ref()==Some(&id){e.Enable(!enabled.as_bool(),&webview2_com::BrowserExtensionEnableCompletedHandler::create(Box::new(move|hr|{hr?;post(hwnd,Event::Command("extensions".into()));Ok(())})))?;}
 entries.push((id,enabled.as_bool(),name));}
 let active_theme=entries.iter().rev().find_map(|(id,en,_)|if *en{crate::extension_pages::extract_theme_json(&icon_profile,id)}else{None});
 post(hwnd,Event::ToolResult(match active_theme{Some(j)=>format!("ext-theme:{j}"),None=>"ext-theme:clear".into()}));
 if let Some(worker)=worker{
     if let Err(error)=worker.try_send(crate::background::Job::Extensions(entries)){
         let job=match error{std::sync::mpsc::TrySendError::Full(job)|std::sync::mpsc::TrySendError::Disconnected(job)=>job};
         if let crate::background::Job::Extensions(rows)=job{
             post(hwnd,Event::ToolResult(crate::background::extension_list(&icon_profile,rows)));
         }
     }
 }else{
     post(hwnd,Event::ToolResult(crate::background::extension_list(&icon_profile,entries)));
 }}Ok(())})))
 })();if let Err(err)=result{self.ui.send(&format!("extstatus:İşlem tamamlanamadı: {err}"));}}
 "permission-rules"=>{crate::permissions::load(arg);if let Some(page)=self.tools.admin.as_ref().or_else(||self.tabs.iter().find_map(|t|t.page.as_ref())){self.sync_permission_rules(page);}}
 "permission-answer"=>{self.answer_permission(crate::permissions::state(if matches!(arg,"allow"|"once"){crate::permissions::Choice::Allow}else{crate::permissions::Choice::Deny}));self.ui.send("permission-answered");}
 "https-only"=>self.https_only=arg=="1",
 "safe-browsing"=>{self.safe_browsing=arg=="1";for page in self.tabs.iter().filter_map(|t|t.page.as_ref()){page.set_safe_browsing(self.safe_browsing);}}
 "prefs"=>{if !crate::private_session()&&arg.len()<2_000_000{
     if let Some(worker)=&self.background{worker.save(arg.to_owned());}else{crate::background::save_preferences(&self.profile,arg);}
 }}
 "init"=>{if crate::private_session(){self.ui.send("prefs:{\x22onboarded\x22:true,\x22privateWindow\x22:true}");return true;}let settings=std::fs::read_to_string(self.profile.join("negative.settings")).unwrap_or_default();self.ui.send(&format!("prefs:{settings}"));}
 "open"=>{if let Ok(url)=crate::policy::destination_with_engine(arg,self.search_engine){self.new_tab(None);self.go(url);}}
 "lock"=>{let id=self.tabs[idx].id;if !self.tools.locks.remove(&id){self.tools.locks.insert(id);}}
 "split"=>{if let Some(previous)=self.tools.split.take(){if let Some(p)=self.tabs.iter().find(|t|t.id==previous).and_then(|t|t.page.as_ref()){p.hide();}}
 if idx!=self.active&&self.tabs[idx].page.is_some(){wake(&mut self.tabs[idx]);self.tools.split=Some(self.tabs[idx].id);}self.arrange();}
 "focusmode"=>{self.ui.focus=!self.ui.focus;self.resize();}
 "transfers"=>{let mut q=url::form_urlencoded::Serializer::new(String::new());for (dl_id,d) in self.tools.history.iter(){let mut path=PWSTR::null();let(mut bytes,mut total)=(0,0);let mut state=COREWEBVIEW2_DOWNLOAD_STATE::default();let(mut paused,mut resume)=(BOOL::default(),BOOL::default());let _=d.BytesReceived(&mut bytes);let _=d.TotalBytesToReceive(&mut total);let _=d.State(&mut state);let _=d.CanResume(&mut resume);let _=d.ResultFilePath(&mut path);let name=take_pwstr(path);let _=&mut paused;q.append_pair("d",&format!("{dl_id}\t{}\t{bytes}\t{total}\t{}\t{}",state.0,resume.as_bool(),name));}self.ui.send(&format!("transfers:{}",q.finish()));}
 "pause"|"resume"|"cancel"=>{if let Some(dl_id)=arg.parse::<u64>().ok(){if let Some((_,d))=self.tools.history.iter().find(|(id,_)|*id==dl_id){let _=match op{"pause"=>d.Pause(),"resume"=>d.Resume(),_=>d.Cancel()};let _=self.publish_download_live(dl_id);}}}
 "dl-reveal"|"dl-open"=>{if let Some((_,d))=arg.parse::<u64>().ok().and_then(|dl_id|self.tools.history.iter().find(|(id,_)|*id==dl_id)){let mut p=PWSTR::null();let _=d.ResultFilePath(&mut p);let path=take_pwstr(p);if op=="dl-reveal"{crate::downloads_ui::reveal_in_explorer(&path);}else{crate::downloads_ui::open_file(&path);}}}
 "mediapause"|"mediaplay"=>{if let Some(p)=&self.tabs[idx].page{p.set_media_paused(op=="mediapause");}}
 "heap"|"mute"|"shot"|"preview"|"capture"|"network"|"reader"|"popout"|"inspect"|"zoom"|"print"=>{let Some(p)=&self.tabs[idx].page else{return true};let core=&p.core;
 match op{"mute"=>{if let Ok(a)=core.cast::<ICoreWebView2_8>(){let mut val=BOOL::default();if a.IsMuted(&mut val).is_ok(){let _=a.SetIsMuted(!val.as_bool());}}}
 "inspect"=>{let _=core.OpenDevToolsWindow();}
 "print"=>{if let Ok(view)=core.cast::<ICoreWebView2_16>(){let _=view.ShowPrintUI(COREWEBVIEW2_PRINT_DIALOG_KIND_BROWSER);}}
 "zoom"=>{if let Ok(z)=arg.parse::<f64>(){let _=p.controller.SetZoomFactor(z.clamp(0.5,2.5));}}
 _=>{let(method,params)=match op{
 "heap"=>("Runtime.getHeapUsage","{}"),"shot"|"preview"=>("Page.captureScreenshot",if op=="preview"{r#"{"format":"jpeg","quality":20}"#}else{r#"{"format":"png"}"#}),
 "capture"=>("Page.captureSnapshot","{}"),
 "reader"=>("Runtime.evaluate",r#"{"expression":"(()=>{const old=document.getElementById('__negative_reader');if(old){old.remove();return}const root=document.querySelector('article,main')||document.body;const link=d=>d.querySelectorAll('a').length;let best=null,score=d=>{const t=(d.innerText||'').trim();return t.length&&t.length<400000?t.length/(1+12*link(d)/(1+d.querySelectorAll('p').length)):0};for(const d of root.querySelectorAll('article,main,section,div,[itemprop=articleBody],.post-content,.entry-content,.article-body,.article-text,#content')){const s=score(d);if(s>(best?.[1]||Math.max(1500,score(root))))best=[d,s]}const e=document.createElement('dialog');e.id='__negative_reader';e.style.cssText='width:min(760px,92vw);max-height:90vh;padding:34px 40px;background:#faf6ee;color:#262329;font:19px/1.75 Georgia,serif;white-space:normal;overflow:auto;border:0;border-radius:14px';const bar=document.createElement('div');bar.style.cssText='display:flex;gap:8px;position:sticky;top:0;background:#faf6ee;padding-bottom:10px';const mk=(t,f)=>{const b=document.createElement('button');b.textContent=t;b.style.cssText='padding:5px 11px;font:14px Segoe UI;cursor:pointer';b.onclick=f;bar.append(b)};const content=document.createElement('div');mk('A−',()=>content.style.fontSize=Math.max(13,parseFloat(getComputedStyle(content).fontSize)-1)+'px');mk('A+',()=>content.style.fontSize=Math.min(32,parseFloat(getComputedStyle(content).fontSize)+1)+'px');mk('Kapat',()=>e.remove());const h=document.createElement('h1');h.textContent=document.title;h.style.cssText='font:600 24px/1.3 Georgia;margin:0 0 12px';content.append(h);const body=document.createElement('div');body.className='reader-body';body.textContent=(best?.[0]||root).innerText;content.append(body);mk('Çevir',async()=>{if(body.dataset.translated)return;const nodes=[];const w=document.createTreeWalker(body,NodeFilter.SHOW_TEXT);let n;while(n=w.nextNode())if(n.nodeValue.trim().length>1)nodes.push(n);const chunks=[];for(const node of nodes){const t=node.nodeValue;for(let at=0;at<t.length;at+=1500)chunks.push([node,t.slice(at,at+1500)])}const from=(document.documentElement.lang||'').slice(0,2);const sl=/^[a-z]{2}$/.test(from)?from:'auto';const tl=(navigator.language||'tr').slice(0,2);let failed=false;for(let i=0;i<chunks.length;i+=4){const out=await Promise.all(chunks.slice(i,i+4).map(async([node,text])=>{try{const r=await fetch('https://translate.googleapis.com/translate_a/single?client=gtx&sl='+sl+'&tl='+tl+'&dt=t&q='+encodeURIComponent(text));const j=await r.json();return Array.isArray(j[0])?j[0].map(p=>p[0]).join(''):null}catch{return null}}));out.forEach((text,k)=>{if(text)chunks[i+k][0].nodeValue=text;else failed=true})}body.dataset.translated=failed?'':'1';if(failed){const t=document.createElement('div');t.textContent='Çeviri hizmetine ulaşılamadı. Bağlantınızı denetleyip yeniden deneyin.';t.style.cssText='font:14px Segoe UI;color:#a33;margin-top:10px';content.append(t)}});e.append(bar,content);document.body.append(e);e.showModal()})()","returnByValue":false}"#),
 "popout"=>("Runtime.evaluate",r#"{"expression":"(async()=>{let v=[...document.querySelectorAll('video')].find(v=>!v.paused)||document.querySelector('video');if(!v)throw Error('Video bulunamadı');await v.requestPictureInPicture()})()","userGesture":true,"awaitPromise":true}"#),
 _=>("Runtime.evaluate",r#"{"expression":"performance.getEntriesByType('resource').slice(-80).map(r=>[r.name,r.initiatorType,Math.round(r.duration),r.transferSize])","returnByValue":true}"#)};
 let hwnd=self.ui.hwnd;let kind=op.to_string();let tid=self.tabs[idx].id;
 let cb=CallDevToolsProtocolMethodCompletedHandler::create(Box::new(move|hr,response|{post(hwnd,Event::ToolResult(format!("result:{kind}:{tid}:{}",if hr.is_ok(){response}else{"{}".into()})));Ok(())}));
 let _=core.CallDevToolsProtocolMethod(PCWSTR(wide(method).as_ptr()),PCWSTR(wide(params).as_ptr()),&cb);}}}
 _=>return false}true
 }
}






fn profile_directory(profile: &std::path::Path) -> PathBuf {
    if profile==default_profile(){return profile.with_file_name("Profiles");}
    if let Some(parent)=profile.parent().filter(|parent|parent.file_name().is_some_and(|name|name=="Profiles")){
        return parent.to_owned();
    }
    profile.join("Profiles")
}

fn profile_name(input: &str) -> Option<String> {
    let value=input.trim();
    (value.len()<=32 && value.bytes().next().is_some_and(|byte|byte.is_ascii_alphanumeric())
        && value.bytes().all(|byte|byte.is_ascii_alphanumeric()||byte==b'-'))
        .then(||value.to_ascii_lowercase())
}

fn session_address(value: &str) -> Option<Url> {
    if value.len() > 8192 { return None; }
    let url=Url::parse(value).ok()?;
    (matches!(url.scheme(),"http"|"https")&&url.host_str().is_some()
        &&url.username().is_empty()&&url.password().is_none()).then_some(url)
}

#[cfg(test)]
mod store_origin_tests {
    use super::store_id;

    #[test]
    fn store_commands_require_the_official_product_address() {
        let id="abcdefghijklmnopabcdefghijklmnop";
        assert_eq!(store_id(&format!("https://chromewebstore.google.com/detail/example/{id}?hl=tr")).as_deref(),Some(id));
        assert!(store_id(&format!("https://example.org/detail/example/{id}")).is_none());
        assert!(store_id(&format!("https://chromewebstore.google.com/detail/extra/example/{id}")).is_none());
        assert!(store_id(&format!("https://user@chromewebstore.google.com/detail/{id}")).is_none());
    }
}
