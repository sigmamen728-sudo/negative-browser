//! Pure-Rust Download Save-As Dialog, Live Progress Notifier & File Actions.
//!
//! 1. Prompts the user where to save every download using the native Windows
//!    `GetSaveFileNameW` dialog (pre-filled with suggested file name & folder).
//! 2. Streams real-time byte progress and completion status to a floating
//!    Liquid Glass download card below the toolbar `#downloadsButton`.
//! 3. Supports 1-click "Klasörde Göster" (Explorer `/select,`) and "Aç".

use std::path::{Path, PathBuf};
use std::process::Command;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::UI::Controls::Dialogs::{
    GetSaveFileNameW, OFN_EXPLORER, OFN_NOCHANGEDIR, OFN_OVERWRITEPROMPT, OFN_PATHMUSTEXIST,
    OPENFILENAMEW,
};

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Spawns a dedicated STA dialog thread so the modal Windows Save-As dialog
/// never blocks WebView2's synchronous callback stack.
pub fn spawn_save_dialog(hwnd: HWND, download_seq: u64, default_full_path: String) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || unsafe {
        let com = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let p = PathBuf::from(&default_full_path);
        let file_name = p
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "indirilen-dosya".to_owned());
        let initial_dir = p
            .parent()
            .map(|d| d.to_string_lossy().into_owned())
            .unwrap_or_default();
        let ext = p
            .extension()
            .map(|e| e.to_string_lossy().into_owned())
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
            hwndOwner: HWND(hwnd_raw as *mut _),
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
            Flags: OFN_OVERWRITEPROMPT | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR | OFN_EXPLORER,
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
            None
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
#downloadsButton{position:relative}
#downloadsButton.dl-active{color:var(--accent)!important;background:color-mix(in srgb,var(--accent) 16%,var(--entry))!important}
#downloadsButton.dl-active::after{content:'';position:absolute;right:4px;top:4px;width:7px;height:7px;border-radius:50%;background:var(--accent);box-shadow:0 0 8px var(--accent);animation:dlPulse 1.1s ease-in-out infinite}
#downloadsButton.dl-done::after{content:'';position:absolute;right:4px;top:4px;width:7px;height:7px;border-radius:50%;background:#10b981;box-shadow:0 0 8px #10b981}
@keyframes dlPulse{0%,100%{transform:scale(.85);opacity:.7}50%{transform:scale(1.2);opacity:1}}

#negDlCard{position:fixed;top:92px;right:14px;z-index:39;width:min(340px,92vw);padding:12px 14px;border-radius:var(--glass-rad,15px);background:color-mix(in srgb,var(--surface,#1c1d28) 94%,#0d0f17);color:var(--ink,#f3f5fa);border:1px solid color-mix(in srgb,var(--accent,#ff6073) 38%,var(--border,#383a4a));box-shadow:0 18px 46px rgba(0,0,0,.44),inset 0 1px 0 rgba(255,255,255,.12);backdrop-filter:blur(20px);display:none;gap:9px;animation:enter .2s cubic-bezier(.22,1,.36,1)}
#negDlCard.show{display:grid}
.dlc-head{display:flex;align-items:center;justify-content:space-between;gap:8px}
.dlc-status{font-size:11px;font-weight:700;letter-spacing:.04em;color:var(--accent)}
.dlc-status.done{color:#10b981}
.dlc-status.err{color:var(--danger,#fb7185)}
.dlc-close{width:22px;height:22px;padding:0;border-radius:50%;display:grid;place-items:center;font-size:14px;color:var(--muted)}
.dlc-close:hover{background:var(--hover);color:var(--ink)}
.dlc-name{font-size:13px;font-weight:650;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.dlc-meta{font-size:11.5px;color:var(--muted);display:flex;justify-content:space-between;gap:8px;font-variant-numeric:tabular-nums}
.dlc-bar{height:5px;border-radius:999px;background:color-mix(in srgb,var(--ink) 12%,transparent);overflow:hidden}
.dlc-fill{height:100%;width:0%;border-radius:999px;background:var(--accent);transition:width .18s ease}
.dlc-fill.done{background:#10b981;width:100%!important}
.dlc-actions{display:flex;gap:6px;flex-wrap:wrap}
.dlc-btn{padding:6px 11px;border-radius:9px;font-size:11.5px;font-weight:600;border:1px solid var(--border);background:var(--entry);color:var(--ink)}
.dlc-btn:hover{border-color:var(--accent)}
.dlc-btn.primary{background:var(--accent);color:var(--accent-text,#111);border-color:var(--accent)}
</style>
<aside id="negDlCard" role="status" aria-live="polite">
  <div class="dlc-head">
    <span id="negDlStatus" class="dlc-status">İNDİRİLİYOR</span>
    <button id="negDlClose" class="dlc-close" title="Kapat" aria-label="Kapat">×</button>
  </div>
  <div id="negDlName" class="dlc-name">—</div>
  <div class="dlc-bar"><div id="negDlFill" class="dlc-fill"></div></div>
  <div class="dlc-meta"><span id="negDlSize">0 KiB</span><span id="negDlPct">0%</span></div>
  <div id="negDlActions" class="dlc-actions"></div>
</aside>
<script>
(()=>{
const card=document.getElementById('negDlCard');
const statusEl=document.getElementById('negDlStatus');
const nameEl=document.getElementById('negDlName');
const fillEl=document.getElementById('negDlFill');
const sizeEl=document.getElementById('negDlSize');
const pctEl=document.getElementById('negDlPct');
const actsEl=document.getElementById('negDlActions');
const closeBtn=document.getElementById('negDlClose');
const dlToolbarBtn=document.getElementById('downloadsButton');
let hideTimer=0;

function fmtBytes(n){
 const b=Number(n)||0;
 if(b<1024)return b+' B';
 if(b<1048576)return (b/1024).toFixed(1)+' KiB';
 return (b/1048576).toFixed(2)+' MiB';
}
function isEn(){return (document.documentElement.lang||'tr')!=='tr';}

closeBtn.onclick=()=>{card.classList.remove('show');dlToolbarBtn?.classList.remove('dl-done');};

window.NegativeDownloads={
 onUpdate(raw){
  try{
   const d=JSON.parse(raw);
   if(!d)return;
   clearTimeout(hideTimer);
   const en=isEn();
   const fileName=(d.path||'').split(/[\\/]/).pop()||(en?'Download':'İndirilen dosya');
   nameEl.textContent=fileName;
   nameEl.title=d.path||fileName;
   actsEl.replaceChildren();

   /* state: 0 = IN_PROGRESS, 1 = INTERRUPTED, 2 = COMPLETED */
   if(d.state===0){
    dlToolbarBtn?.classList.remove('dl-done');
    dlToolbarBtn?.classList.add('dl-active');
    statusEl.className='dlc-status';
    statusEl.textContent=en?'DOWNLOADING...':'İNDİRİLİYOR...';
    fillEl.classList.remove('done');
    const pct=d.total>0?Math.min(100,Math.round((d.bytes/d.total)*100)):0;
    fillEl.style.width=(d.total>0?pct:35)+'%';
    sizeEl.textContent=fmtBytes(d.bytes)+(d.total>0?' / '+fmtBytes(d.total):'');
    pctEl.textContent=d.total>0?(pct+'%'):'';
    const cancelBtn=document.createElement('button');
    cancelBtn.className='dlc-btn';
    cancelBtn.textContent=en?'Cancel':'İptal';
    cancelBtn.onclick=()=>chrome.webview.postMessage('cancel '+d.id);
    const allBtn=document.createElement('button');
    allBtn.className='dlc-btn';
    allBtn.textContent=en?'All Downloads':'Tüm İndirmeler';
    allBtn.onclick=()=>{card.classList.remove('show');dlToolbarBtn?.click();};
    actsEl.append(cancelBtn,allBtn);
    card.classList.add('show');
   }else if(d.state===2){
    dlToolbarBtn?.classList.remove('dl-active');
    dlToolbarBtn?.classList.add('dl-done');
    statusEl.className='dlc-status done';
    statusEl.textContent=en?'✓ DOWNLOAD COMPLETE':'✓ İNDİRME TAMAMLANDI';
    fillEl.classList.add('done');
    sizeEl.textContent=fmtBytes(d.bytes||d.total);
    pctEl.textContent='100%';
    const openBtn=document.createElement('button');
    openBtn.className='dlc-btn primary';
    openBtn.textContent=en?'Open File':'Dosyayı Aç';
    openBtn.onclick=()=>chrome.webview.postMessage('dl-open '+d.id);
    const dirBtn=document.createElement('button');
    dirBtn.className='dlc-btn';
    dirBtn.textContent=en?'Show in Folder':'Klasörde Göster';
    dirBtn.onclick=()=>chrome.webview.postMessage('dl-reveal '+d.id);
    actsEl.append(openBtn,dirBtn);
    card.classList.add('show');
    hideTimer=setTimeout(()=>dlToolbarBtn?.classList.remove('dl-done'),12000);
   }else{
    dlToolbarBtn?.classList.remove('dl-active');
    statusEl.className='dlc-status err';
    statusEl.textContent=en?'DOWNLOAD CANCELLED / FAILED':'İNDİRME İPTAL EDİLDİ';
    fillEl.classList.remove('done');
    fillEl.style.width='0%';
    sizeEl.textContent=fmtBytes(d.bytes);
    pctEl.textContent='';
    card.classList.add('show');
    hideTimer=setTimeout(()=>card.classList.remove('show'),3200);
   }
  }catch{}
 }
};
})();
</script>"#
}
