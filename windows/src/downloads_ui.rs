//! Pure-Rust Download Save-As Dialog, Toolbar Progress Ring & File Actions.
//!
//! 1. Prompts the user where to save every download using the native Windows
//!    `GetSaveFileNameW` dialog on a dedicated STA thread (with `hwndOwner = NULL`
//!    to avoid cross-thread modal deadlocks, and automatic fallback on dialog error).
//! 2. Renders a Brave/Chrome-style animated SVG circular progress ring + live `%`
//!    badge directly on the toolbar `#downloadsButton` (always visible on every site).
//! 3. Supports 1-click "Klasörde Göster" (Explorer `/select,`) and "Aç".

#[cfg(target_os = "windows")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::Command;
#[cfg(target_os = "windows")]
use windows::core::{PCWSTR, PWSTR};
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::HWND;
#[cfg(target_os = "windows")]
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
#[cfg(target_os = "windows")]
use windows::Win32::UI::Controls::Dialogs::{
    CommDlgExtendedError, GetSaveFileNameW, OFN_ENABLEHOOK, OFN_EXPLORER, OFN_NOCHANGEDIR,
    OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST, OPENFILENAMEW,
};
#[cfg(target_os = "windows")]
use windows::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, GetParent, SetForegroundWindow, SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST,
    SWP_NOMOVE, SWP_NOSIZE, WM_INITDIALOG,
};

#[cfg(target_os = "windows")]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[cfg(target_os = "windows")]
fn sanitize_filename(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            c if (c as u32) < 0x20 => '_',
            c => c,
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.');
    if trimmed.is_empty() {
        "indirilen-dosya".to_owned()
    } else {
        trimmed.to_owned()
    }
}

#[cfg(target_os = "windows")]
fn user_folder(sub: &str) -> String {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let p = PathBuf::from(profile).join(sub);
        let _ = std::fs::create_dir_all(&p);
        if p.is_dir() {
            return p.to_string_lossy().into_owned();
        }
    }
    String::new()
}

/// Builds JSON payload for the custom built-in Liquid Glass Save-As modal.
#[cfg(target_os = "windows")]
pub fn prompt_payload_json(seq: u64, default_full_path: &str, total_bytes: i64) -> String {
    let p = PathBuf::from(default_full_path);
    let raw_name = p
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "indirilen-dosya".to_owned());
    let file_name = sanitize_filename(&raw_name);
    let downloads = user_folder("Downloads");
    let desktop = user_folder("Desktop");
    let documents = user_folder("Documents");
    let default_dir = p
        .parent()
        .filter(|d| d.is_dir())
        .map(|d| d.to_string_lossy().into_owned())
        .unwrap_or_else(|| downloads.clone());
    format!(
        "{{\"seq\":{},\"name\":{},\"total\":{},\"dir\":{},\"downloads\":{},\"desktop\":{},\"documents\":{}}}",
        seq,
        json_escape(&file_name),
        total_bytes.max(0),
        json_escape(&default_dir),
        json_escape(&downloads),
        json_escape(&desktop),
        json_escape(&documents),
    )
}

/// Opens the modern Windows folder picker (`IFileOpenDialog` with `FOS_PICKFOLDERS`)
/// on a worker STA thread so the user can pick any custom folder from the Save-As modal.
#[cfg(target_os = "windows")]
pub fn spawn_folder_picker(hwnd: HWND) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || unsafe {
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
        use windows::Win32::UI::Shell::{
            FileOpenDialog, IFileOpenDialog, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST,
            FOS_PICKFOLDERS, SIGDN_FILESYSPATH,
        };
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let picked = (|| -> windows::core::Result<String> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let opts = dialog.GetOptions()?;
            dialog.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)?;
            dialog.Show(None)?;
            let item = dialog.GetResult()?;
            let raw = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            Ok(webview2_com::take_pwstr(raw))
        })()
        .ok();
        if com.is_ok() {
            CoUninitialize();
        }
        if let Some(dir) = picked {
            if !dir.trim().is_empty() {
                crate::post(
                    HWND(hwnd_raw as *mut _),
                    crate::Event::DownloadFolderPicked(dir),
                );
            }
        }
    });
}

#[cfg(target_os = "windows")]
fn default_downloads_dir() -> String {
    if let Ok(profile) = std::env::var("USERPROFILE") {
        let dl = PathBuf::from(profile).join("Downloads");
        let _ = std::fs::create_dir_all(&dl);
        if dl.is_dir() {
            return dl.to_string_lossy().into_owned();
        }
    }
    String::new()
}

/// Spawns a dedicated STA dialog thread so the modal Windows Save-As dialog
/// never blocks WebView2's synchronous callback stack and never deadlocks across threads.
#[cfg(target_os = "windows")]
unsafe extern "system" fn save_dialog_hook(
    hdlg: HWND,
    msg: u32,
    _wp: windows::Win32::Foundation::WPARAM,
    _lp: windows::Win32::Foundation::LPARAM,
) -> usize {
    if msg == WM_INITDIALOG {
        let dialog = GetParent(hdlg).unwrap_or(hdlg);
        let _ = SetWindowPos(dialog, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = SetWindowPos(dialog, Some(HWND_NOTOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        let _ = BringWindowToTop(dialog);
        let _ = SetForegroundWindow(dialog);
    }
    0
}

#[cfg(target_os = "windows")]
pub fn spawn_save_dialog(hwnd: HWND, download_seq: u64, default_full_path: String) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let p = PathBuf::from(&default_full_path);
        let raw_name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "indirilen-dosya".to_owned());
        let file_name = sanitize_filename(&raw_name);
        let initial_dir = p
            .parent()
            .filter(|d| d.is_dir())
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_else(default_downloads_dir);
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
            .filter(|e| !e.is_empty() && e.len() <= 16 && e.chars().all(|c| c.is_ascii_alphanumeric()))
            .unwrap_or_default();

        let mut buf = vec![0u16; 32768];
        for (i, u) in file_name.encode_utf16().take(buf.len() - 2).enumerate() {
            buf[i] = u;
        }

        let filter_str = if !ext.is_empty() {
            format!(
                "{} Dosyası (*.{})\0*.{}\0Tüm Dosyalar (*.*)\0*.*\0\0",
                ext.to_ascii_uppercase(),
                ext,
                ext
            )
        } else {
            "Tüm Dosyalar (*.*)\0*.*\0\0".to_owned()
        };
        let filter_w: Vec<u16> = filter_str.encode_utf16().collect();
        let dir_w = to_wide(&initial_dir);
        let ext_w = to_wide(&ext);
        let title_w = to_wide("Dosyayı nereye kaydetmek istiyorsunuz?");

        let mut dlg = OPENFILENAMEW {
            lStructSize: size_of::<OPENFILENAMEW>() as u32,
            // Use NULL owner on worker STA thread to prevent cross-thread modal dialog failures.
            hwndOwner: HWND::default(),
            lpstrFile: PWSTR(buf.as_mut_ptr()),
            nMaxFile: buf.len() as u32,
            lpstrFilter: PCWSTR(filter_w.as_ptr()),
            lpstrInitialDir: if initial_dir.is_empty() {
                PCWSTR::null()
            } else {
                PCWSTR(dir_w.as_ptr())
            },
            lpstrTitle: PCWSTR(title_w.as_ptr()),
            lpstrDefExt: if ext.is_empty() {
                PCWSTR::null()
            } else {
                PCWSTR(ext_w.as_ptr())
            },
            Flags: OFN_OVERWRITEPROMPT
                | OFN_PATHMUSTEXIST
                | OFN_NOCHANGEDIR
                | OFN_EXPLORER
                | OFN_ENABLEHOOK,
            lpfnHook: Some(save_dialog_hook),
            ..Default::default()
        };

        let chosen = if GetSaveFileNameW(&mut dlg).as_bool() {
            let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
            let s = String::from_utf16_lossy(&buf[..end]).trim().to_owned();
            if s.is_empty() {
                None
            } else {
                Some(s)
            }
        } else {
            // CommDlgExtendedError() == 0 means the user clicked Cancel.
            // Non-zero means a dialog initialization error -> fall back to default path so download still works.
            if CommDlgExtendedError().0 != 0 {
                if !default_full_path.trim().is_empty() {
                    Some(default_full_path)
                } else if !initial_dir.is_empty() {
                    Some(PathBuf::from(&initial_dir).join(&file_name).to_string_lossy().into_owned())
                } else {
                    None
                }
            } else {
                None
            }
        };

        if com.is_ok() {
            CoUninitialize();
        }
        crate::post(
            HWND(hwnd_raw as *mut _),
            crate::Event::DownloadChosen(download_seq, chosen),
        );
    });
}

#[cfg(target_os = "windows")]
pub fn reveal_in_explorer(path: &str) {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return;
    }
    let p = Path::new(trimmed);
    if p.exists() {
        let _ = Command::new("explorer.exe")
            .arg(format!("/select,\"{}\"", p.display()))
            .spawn();
    } else if let Some(parent) = p.parent() {
        if parent.exists() {
            let _ = Command::new("explorer.exe").arg(parent).spawn();
        }
    }
}

#[cfg(target_os = "windows")]
pub fn open_file(path: &str) {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return;
    }
    let p = Path::new(trimmed);
    if p.exists() {
        let _ = Command::new("explorer.exe").arg(p).spawn();
    }
}

pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn shell_bootstrap() -> &'static str {
    r#"<style>
#downloadsButton{position:relative;display:inline-flex;align-items:center;justify-content:center;gap:5px;transition:width .18s ease,padding .18s ease,background .18s ease,color .18s ease}
#downloadsButton.dl-active{width:auto!important;min-width:34px;padding:0 9px!important;color:var(--accent)!important;background:color-mix(in srgb,var(--accent) 18%,var(--entry))!important;border:1px solid color-mix(in srgb,var(--accent) 50%,transparent)!important;box-shadow:0 0 12px color-mix(in srgb,var(--accent) 24%,transparent)}
#downloadsButton.dl-done{width:auto!important;min-width:34px;padding:0 9px!important;color:#10b981!important;background:color-mix(in srgb,#10b981 18%,var(--entry))!important;border:1px solid color-mix(in srgb,#10b981 55%,transparent)!important;animation:dlDonePop .45s cubic-bezier(.22,1.35,.36,1)}
.dl-ring-wrap{position:relative;width:19px;height:19px;display:inline-grid;place-items:center;flex:none}
.dl-ring-svg{position:absolute;inset:-3px;width:25px;height:25px;transform:rotate(-90deg);pointer-events:none;opacity:0;transition:opacity .15s}
#downloadsButton.dl-active .dl-ring-svg,#downloadsButton.dl-done .dl-ring-svg{opacity:1}
.dl-ring-bg{fill:none;stroke:color-mix(in srgb,var(--ink) 18%,transparent);stroke-width:2.2}
.dl-ring-fg{fill:none;stroke:var(--accent);stroke-width:2.3;stroke-linecap:round;stroke-dasharray:62.83;stroke-dashoffset:62.83;transition:stroke-dashoffset .18s linear,stroke .2s}
#downloadsButton.dl-done .dl-ring-fg{stroke:#10b981;stroke-dashoffset:0!important}
#downloadsButton.dl-indet .dl-ring-svg{animation:dlSpin 1.1s linear infinite}
.dl-pill-txt{font-size:11px;font-weight:700;font-variant-numeric:tabular-nums;letter-spacing:.01em;display:none;white-space:nowrap}
#downloadsButton.dl-active .dl-pill-txt,#downloadsButton.dl-done .dl-pill-txt{display:inline}
@keyframes dlSpin{to{transform:rotate(270deg)}}
@keyframes dlDonePop{0%{transform:scale(.9)}55%{transform:scale(1.12)}100%{transform:scale(1)}}
#negSaveBackdrop{position:fixed;inset:0;z-index:9990;display:grid;place-items:center;background:rgba(8,7,12,.58);backdrop-filter:blur(14px);-webkit-backdrop-filter:blur(14px);animation:enter .16s ease}
#negSaveBackdrop[hidden]{display:none!important}
.neg-save-card{width:min(92vw,450px);padding:20px 22px 18px;border-radius:18px;background:color-mix(in srgb,var(--toolbar,#211e27) 88%,var(--entry,#18161e));border:1px solid color-mix(in srgb,var(--accent,#ff6073) 34%,var(--border,#464050));box-shadow:0 24px 64px rgba(0,0,0,.5),inset 0 1px 0 rgba(255,255,255,.12);color:var(--ink,#f3eef5);display:flex;flex-direction:column;gap:14px}
.neg-save-head{display:flex;align-items:center;gap:12px}
.neg-save-ico{width:40px;height:40px;border-radius:12px;display:grid;place-items:center;background:color-mix(in srgb,var(--accent,#ff6073) 18%,var(--entry));color:var(--accent,#ff6073);flex:none}
.neg-save-ico svg{width:20px;height:20px;stroke:currentColor;fill:none;stroke-width:2;stroke-linecap:round;stroke-linejoin:round}
.neg-save-head h3{margin:0;font-size:15.5px;font-weight:700}
.neg-save-head small{display:block;color:var(--muted,#b6adc0);font-size:12px;margin-top:2px}
.neg-save-field{display:flex;flex-direction:column;gap:6px}
.neg-save-field label{font-size:11.5px;font-weight:600;color:var(--muted,#b6adc0);letter-spacing:.02em}
.neg-save-field input{width:100%;height:36px;padding:0 12px;border-radius:10px;border:1px solid var(--border,#464050);background:var(--entry,#18161e);color:var(--ink,#f3eef5);font-size:13px;outline:none}
.neg-save-field input:focus{border-color:var(--accent,#ff6073);box-shadow:0 0 0 3px color-mix(in srgb,var(--accent,#ff6073) 20%,transparent)}
.neg-save-dirs{display:flex;flex-wrap:wrap;gap:6px}
.neg-save-dir{height:30px;padding:0 11px;border-radius:9px;font-size:12px;font-weight:600;background:color-mix(in srgb,var(--ink) 7%,transparent);border:1px solid color-mix(in srgb,var(--border) 70%,transparent);color:var(--ink);cursor:pointer;transition:background .14s,border-color .14s}
.neg-save-dir:hover{background:color-mix(in srgb,var(--accent) 16%,var(--entry))}
.neg-save-dir.active{background:color-mix(in srgb,var(--accent) 22%,var(--entry));border-color:color-mix(in srgb,var(--accent) 60%,transparent);color:var(--ink)}
.neg-save-path{font-size:11.5px;color:var(--muted);background:color-mix(in srgb,var(--entry) 70%,transparent);border:1px solid color-mix(in srgb,var(--border) 50%,transparent);border-radius:8px;padding:7px 10px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.neg-save-actions{display:flex;justify-content:flex-end;gap:8px;margin-top:2px}
.neg-save-btn{height:34px;padding:0 16px;border-radius:10px;font-size:13px;font-weight:650;cursor:pointer;border:1px solid var(--border);background:var(--entry);color:var(--ink)}
.neg-save-btn.primary{background:var(--accent,#ff6073);border-color:transparent;color:#141016}
.neg-save-btn.primary:hover{filter:brightness(1.08)}
</style>
<script>
(()=>{
const dlBtn=document.getElementById('downloadsButton');
let ringFg=null,pillTxt=null,doneTimer=0;

function ensureRing(){
 if(!dlBtn||ringFg)return;
 const existingIcon=dlBtn.querySelector('svg');
 const wrap=document.createElement('span');
 wrap.className='dl-ring-wrap';
 const ring=document.createElementNS('http://www.w3.org/2000/svg','svg');
 ring.setAttribute('viewBox','0 0 24 24');
 ring.setAttribute('class','dl-ring-svg');
 ring.innerHTML='<circle class="dl-ring-bg" cx="12" cy="12" r="10"/><circle class="dl-ring-fg" cx="12" cy="12" r="10"/>';
 ringFg=ring.querySelector('.dl-ring-fg');
 wrap.append(ring);
 if(existingIcon)wrap.append(existingIcon);
 pillTxt=document.createElement('span');
 pillTxt.className='dl-pill-txt';
 dlBtn.replaceChildren(wrap,pillTxt);
}

const speedMap=new Map();

window.NegativeDownloads={
 items:[],
 speedFor(item){
  const now=Date.now();
  const prev=speedMap.get(item.id);
  let bps=0;
  if(item.state===0){
   if(prev&&now>prev.t&&item.bytes>=prev.b){
    const dt=(now-prev.t)/1000;
    const inst=(item.bytes-prev.b)/Math.max(dt,0.05);
    bps=prev.bps?prev.bps*0.65+inst*0.35:inst;
   }else if(prev){
    bps=prev.bps||0;
   }
   if(!prev||now-prev.t>=350){
    speedMap.set(item.id,{b:item.bytes,t:now,bps});
   }
  }else{
   speedMap.delete(item.id);
  }
  return bps;
 },
 onList(raw){
  try{
   const arr=JSON.parse(raw);
   if(!Array.isArray(arr))return;
   this.items=arr.map(item=>({...item,bps:this.speedFor(item)}));
   this.syncToolbar();
  }catch{}
 },
 onUpdate(raw){
  try{
   const d=JSON.parse(raw);
   if(!d)return;
   const idx=this.items.findIndex(x=>x.id===d.id);
   const next={...d,bps:this.speedFor(d)};
   if(idx>=0)this.items[idx]=next;
   else this.items.unshift(next);
   this.syncToolbar(d.state===2);
  }catch{}
 },
 syncToolbar(justCompleted=false){
  ensureRing();
  if(!dlBtn||!ringFg||!pillTxt)return;
  const active=this.items.filter(x=>x.state===0);
  if(active.length>0){
   clearTimeout(doneTimer);
   let sumBytes=0,sumTotal=0,known=false;
   for(const a of active){
    sumBytes+=Number(a.bytes)||0;
    if(a.total>0){sumTotal+=Number(a.total);known=true;}
   }
   dlBtn.classList.remove('dl-done');
   dlBtn.classList.add('dl-active');
   if(known&&sumTotal>0){
    const pct=Math.min(100,Math.max(0,Math.round((sumBytes/sumTotal)*100)));
    dlBtn.classList.remove('dl-indet');
    ringFg.style.strokeDashoffset=String(62.83*(1-pct/100));
    pillTxt.textContent=pct+'%';
   }else{
    dlBtn.classList.add('dl-indet');
    ringFg.style.strokeDashoffset='42';
    pillTxt.textContent=active.length>1?(active.length+' ↓'):'↓';
   }
  }else if(justCompleted){
   dlBtn.classList.remove('dl-active','dl-indet');
   dlBtn.classList.add('dl-done');
   ringFg.style.strokeDashoffset='0';
   pillTxt.textContent='✓';
   clearTimeout(doneTimer);
   doneTimer=setTimeout(()=>{dlBtn.classList.remove('dl-done');pillTxt.textContent='';},9000);
  }else{
   dlBtn.classList.remove('dl-active','dl-indet');
   if(!dlBtn.classList.contains('dl-done'))pillTxt.textContent='';
  }
 },
 clearDone(){
  clearTimeout(doneTimer);
  if(dlBtn&&!dlBtn.classList.contains('dl-active')){
   dlBtn.classList.remove('dl-done');
   if(pillTxt)pillTxt.textContent='';
  }
 },
 _prompt:null,
 _el:null,
 _fmt(v){
  let n=Math.max(0,Number(v)||0);
  if(!n)return '';
  const u=['B','KB','MB','GB','TB','PB'];
  let i=0;while(n>=1024&&i<u.length-1){n/=1024;i++;}
  return (i===0?Math.round(n):n>=100?n.toFixed(0):n>=10?n.toFixed(1):n.toFixed(2))+' '+u[i];
 },
 _ensureModal(){
  if(this._el)return this._el;
  const wrap=document.createElement('div');
  wrap.id='negSaveBackdrop';
  wrap.hidden=true;
  wrap.innerHTML='<div class="neg-save-card" role="dialog" aria-modal="true"><div class="neg-save-head"><div class="neg-save-ico"><svg viewBox="0 0 24 24"><path d="M12 3v12"/><path d="M7 10l5 5 5-5"/><path d="M4 20h16"/></svg></div><div><h3 id="negSaveTitle">Dosyayı Kaydet</h3><small id="negSaveSub"></small></div></div><div class="neg-save-field"><label id="negSaveNameLbl">Dosya adı</label><input id="negSaveName" type="text" autocomplete="off"></div><div class="neg-save-field"><label id="negSaveDirLbl">Konum</label><div class="neg-save-dirs" id="negSaveDirs"></div><div class="neg-save-path" id="negSavePreview"></div></div><div class="neg-save-actions"><button type="button" class="neg-save-btn" id="negSaveCancel">İptal</button><button type="button" class="neg-save-btn primary" id="negSaveOk">İndir</button></div></div>';
  document.body.appendChild(wrap);
  const nameIn=wrap.querySelector('#negSaveName');
  const prevEl=wrap.querySelector('#negSavePreview');
  const okBtn=wrap.querySelector('#negSaveOk');
  const cancelBtn=wrap.querySelector('#negSaveCancel');
  const updatePreview=()=>{
   if(!this._prompt)return;
   const sep=(this._prompt.dir||'').includes('\\')?'\\':'/';
   const base=(this._prompt.dir||'').replace(/[\\/]+$/,'');
   const fn=(nameIn.value||this._prompt.name||'dosya').trim().replace(/[<>:"/\\|?*]/g,'_');
   prevEl.textContent=base?(base+sep+fn):fn;
   prevEl.title=prevEl.textContent;
  };
  this._updatePreview=updatePreview;
  nameIn.oninput=updatePreview;
  const confirm=()=>{
   if(!this._prompt)return;
   updatePreview();
   const seq=this._prompt.seq;
   const full=prevEl.textContent;
   this._prompt=null;
   wrap.hidden=true;
   window.chrome?.webview?.postMessage('dl-confirm '+seq+' '+full);
  };
  const cancel=()=>{
   if(!this._prompt)return;
   const seq=this._prompt.seq;
   this._prompt=null;
   wrap.hidden=true;
   window.chrome?.webview?.postMessage('dl-cancel '+seq);
  };
  okBtn.onclick=confirm;
  cancelBtn.onclick=cancel;
  wrap.addEventListener('pointerdown',e=>{if(e.target===wrap)cancel();});
  nameIn.addEventListener('keydown',e=>{if(e.key==='Enter'){e.preventDefault();confirm();}else if(e.key==='Escape'){e.preventDefault();cancel();}});
  this._el=wrap;
  return wrap;
 },
 openPrompt(raw){
  try{
   const d=JSON.parse(raw);
   const isEn=(document.documentElement.lang||'tr').startsWith('en');
   const wrap=this._ensureModal();
   this._prompt={...d};
   wrap.querySelector('#negSaveTitle').textContent=isEn?'Save File':'Dosyayı Kaydet';
   wrap.querySelector('#negSaveSub').textContent=d.total>0?(isEn?'Size: ':'Boyut: ')+this._fmt(d.total):(isEn?'Choose destination folder':'Kaydedilecek konumu seçin');
   wrap.querySelector('#negSaveNameLbl').textContent=isEn?'File name':'Dosya adı';
   wrap.querySelector('#negSaveDirLbl').textContent=isEn?'Save location':'Kayıt konumu';
   wrap.querySelector('#negSaveCancel').textContent=isEn?'Cancel':'İptal';
   wrap.querySelector('#negSaveOk').textContent=isEn?'Download':'İndir';
   const nameIn=wrap.querySelector('#negSaveName');
   nameIn.value=d.name||'';
   const dirsBox=wrap.querySelector('#negSaveDirs');
   dirsBox.replaceChildren();
   const presets=[
    [d.downloads,isEn?'Downloads':'İndirilenler'],
    [d.desktop,isEn?'Desktop':'Masaüstü'],
    [d.documents,isEn?'Documents':'Belgeler']
   ].filter(x=>x[0]);
   const renderActive=()=>{
    for(const b of dirsBox.querySelectorAll('.neg-save-dir[data-dir]')){
     b.classList.toggle('active',b.dataset.dir===this._prompt?.dir);
    }
    this._updatePreview();
   };
   for(const [path,label] of presets){
    const b=document.createElement('button');
    b.type='button';b.className='neg-save-dir';b.dataset.dir=path;b.textContent=label;
    b.onclick=()=>{if(this._prompt){this._prompt.dir=path;renderActive();}};
    dirsBox.appendChild(b);
   }
   const pick=document.createElement('button');
   pick.type='button';pick.className='neg-save-dir';pick.textContent=isEn?'Choose folder…':'Klasör seç…';
   pick.onclick=()=>window.chrome?.webview?.postMessage('dl-pick-folder');
   dirsBox.appendChild(pick);
   renderActive();
   wrap.hidden=false;
   setTimeout(()=>{nameIn.focus();const dot=nameIn.value.lastIndexOf('.');if(dot>0)nameIn.setSelectionRange(0,dot);else nameIn.select();},30);
  }catch{}
 },
 setFolder(dir){
  if(!this._prompt||!dir)return;
  this._prompt.dir=dir;
  if(this._el){
   for(const b of this._el.querySelectorAll('.neg-save-dir[data-dir]')){
    b.classList.toggle('active',b.dataset.dir===dir);
   }
  }
  this._updatePreview&&this._updatePreview();
 }
};
window.chrome?.webview?.addEventListener('message',({data})=>{
 if(typeof data!=='string')return;
 if(data.startsWith('dl-prompt:'))window.NegativeDownloads.openPrompt(data.slice(10));
 else if(data.startsWith('dl-folder:'))window.NegativeDownloads.setFolder(data.slice(10));
});
})();
</script>"#
}
