//! Pure-Rust GitHub Release Update Checker & 1-Click Installer for NEGATIVE Browser.
//!
//! Checks `https://api.github.com/repos/sigmamen728-sudo/negative-browser/releases/latest`
//! asynchronously in the background without blocking startup, compares semantic versions
//! against `CARGO_PKG_VERSION`, and offers a 1-click automatic download & upgrade.

use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::Foundation::HWND;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST_API_URL: &str =
    "https://api.github.com/repos/sigmamen728-sudo/negative-browser/releases/latest";
const RELEASES_PAGE_URL: &str =
    "https://github.com/sigmamen728-sudo/negative-browser/releases/latest";

/// Parses a version string like `v5.1.2` or `5.0.0-beta` into `(major, minor, patch, is_stable)`.
fn parse_semver(raw: &str) -> Option<(u32, u32, u32, bool)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }
    let (core, pre) = match trimmed.split_once('-') {
        Some((c, p)) => (c, !p.trim().is_empty()),
        None => (trimmed, false),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u32>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u32>().ok()?;
    Some((major, minor, patch, !pre))
}

pub fn is_newer(remote_tag: &str, local_ver: &str) -> bool {
    let ( Some(r), Some(l) ) = (parse_semver(remote_tag), parse_semver(local_ver)) else {
        return false;
    };
    r > l
}

/// Minimal zero-dependency JSON string field extractor for GitHub Release JSON.
fn extract_json_str(json: &str, key: &str) -> Option<String> {
    let needle = format!("\"{key}\"");
    let mut rest = json;
    while let Some(pos) = rest.find(&needle) {
        rest = &rest[pos + needle.len()..];
        let after_colon = rest.trim_start();
        let Some(after_colon) = after_colon.strip_prefix(':') else {
            continue;
        };
        let after_colon = after_colon.trim_start();
        let Some(mut chars_str) = after_colon.strip_prefix('"') else {
            continue;
        };
        let mut out = String::new();
        let mut escaped = false;
        for (idx, ch) in chars_str.char_indices() {
            if escaped {
                match ch {
                    'n' => out.push('\n'),
                    'r' => out.push('\r'),
                    't' => out.push('\t'),
                    other => out.push(other),
                }
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                chars_str = &chars_str[idx..];
                let _ = chars_str;
                return Some(out);
            } else {
                out.push(ch);
            }
        }
    }
    None
}

/// Finds the Windows Setup `.exe` `browser_download_url` inside GitHub's `assets` array.
fn extract_windows_setup_url(json: &str) -> Option<String> {
    let needle = "\"browser_download_url\"";
    let mut search = json;
    while let Some(pos) = search.find(needle) {
        let slice = &search[pos..];
        if let Some(url) = extract_json_str(slice, "browser_download_url") {
            let lower = url.to_ascii_lowercase();
            if lower.starts_with("https://github.com/sigmamen728-sudo/negative-browser/releases/download/")
                && lower.ends_with(".exe")
            {
                return Some(url);
            }
        }
        search = &search[pos + needle.len()..];
    }
    None
}

fn json_escape(s: &str) -> String {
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

/// Spawns an asynchronous check against GitHub's latest release endpoint.
/// If `manual == true`, notifies the user even when already up to date or offline.
pub fn spawn_check(hwnd: HWND, manual: bool) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let ua = format!("User-Agent: NEGATIVE-Browser/{CURRENT_VERSION}");
        let out = Command::new("curl.exe")
            .args([
                "-fsSL",
                "--max-time",
                "9",
                "-H",
                "Accept: application/vnd.github+json",
                "-H",
                &ua,
                LATEST_API_URL,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .output();

        let Ok(o) = out else {
            if manual {
                crate::post(
                    HWND(hwnd_raw as *mut _),
                    crate::Event::UpdateCheckStatus("offline".to_owned()),
                );
            }
            return;
        };
        if !o.status.success() {
            if manual {
                crate::post(
                    HWND(hwnd_raw as *mut _),
                    crate::Event::UpdateCheckStatus("offline".to_owned()),
                );
            }
            return;
        }

        let body = String::from_utf8_lossy(&o.stdout);
        let Some(tag) = extract_json_str(&body, "tag_name") else {
            if manual {
                crate::post(
                    HWND(hwnd_raw as *mut _),
                    crate::Event::UpdateCheckStatus("up-to-date".to_owned()),
                );
            }
            return;
        };

        if is_newer(&tag, CURRENT_VERSION) {
            let page_url =
                extract_json_str(&body, "html_url").unwrap_or_else(|| RELEASES_PAGE_URL.to_owned());
            let setup_url = extract_windows_setup_url(&body).unwrap_or_default();
            let clean_ver = tag.trim_start_matches(['v', 'V']);
            let payload = format!(
                "{{\"current\":{},\"latest\":{},\"tag\":{},\"setupUrl\":{},\"pageUrl\":{}}}",
                json_escape(CURRENT_VERSION),
                json_escape(clean_ver),
                json_escape(&tag),
                json_escape(&setup_url),
                json_escape(&page_url),
            );
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateAvailable(payload),
            );
        } else if manual {
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateCheckStatus("up-to-date".to_owned()),
            );
        }
    });
}

/// Downloads the official Windows Setup `.exe` from GitHub Releases and launches it.
pub fn spawn_download_and_install(hwnd: HWND, setup_url: String) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let lower = setup_url.to_ascii_lowercase();
        if !lower.starts_with("https://github.com/sigmamen728-sudo/negative-browser/releases/download/")
            || !lower.ends_with(".exe")
        {
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateCheckStatus("failed".to_owned()),
            );
            return;
        }
        let dest = std::env::temp_dir().join("NEGATIVE-GitHub-Update-Setup.exe");
        let _ = std::fs::remove_file(&dest);
        let status = Command::new("curl.exe")
            .args([
                "-fSL",
                "--max-time",
                "120",
                "-o",
                &dest.to_string_lossy(),
                &setup_url,
            ])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        if matches!(status, Ok(s) if s.success()) && dest.exists() {
            let _ = Command::new(&dest).spawn();
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateCheckStatus("launching".to_owned()),
            );
        } else {
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateCheckStatus("failed".to_owned()),
            );
        }
    });
}

/// Shell UI banner & controls for GitHub update notifications.
pub fn shell_bootstrap() -> String {
    format!(
        r#"<style>
#negUpdateBanner{{position:fixed;top:98px;right:14px;z-index:38;width:min(350px,92vw);padding:13px 15px;border-radius:var(--glass-rad,16px);background:color-mix(in srgb,var(--surface,#1c1d28) 92%,#0e1018);color:var(--ink,#f4f6fb);border:1px solid color-mix(in srgb,var(--accent,#ff6073) 48%,var(--border,#383a4a));box-shadow:0 18px 48px rgba(0,0,0,.42),inset 0 1px 0 rgba(255,255,255,.14);backdrop-filter:blur(20px);display:none;gap:10px;animation:enter .24s cubic-bezier(.22,1,.36,1)}}
#negUpdateBanner.show{{display:grid}}
.upd-top{{display:flex;align-items:flex-start;justify-content:space-between;gap:10px}}
.upd-badge{{display:inline-flex;align-items:center;gap:6px;font-size:11px;font-weight:700;padding:3px 8px;border-radius:999px;background:color-mix(in srgb,var(--accent) 20%,transparent);color:var(--accent)}}
.upd-title{{font-size:13.5px;font-weight:700;margin-top:5px;color:var(--ink)}}
.upd-sub{{font-size:11.5px;color:var(--muted);line-height:1.4}}
.upd-close{{width:24px;height:24px;border-radius:50%;display:grid;place-items:center;font-size:15px;color:var(--muted);padding:0}}
.upd-close:hover{{background:var(--hover);color:var(--ink)}}
.upd-actions{{display:flex;gap:7px;flex-wrap:wrap}}
.upd-btn{{padding:7px 13px;border-radius:10px;font-size:12px;font-weight:600;border:1px solid var(--border);background:var(--entry);color:var(--ink)}}
.upd-btn:hover{{border-color:var(--accent)}}
.upd-btn.primary{{background:var(--accent);color:var(--accent-text,#111);border-color:var(--accent)}}
.upd-btn:disabled{{opacity:.6;cursor:default}}
</style>
<aside id="negUpdateBanner" role="status" aria-live="polite">
  <div class="upd-top">
    <div>
      <span class="upd-badge">✦ GITHUB GÜNCELLEMESİ</span>
      <div id="negUpdTitle" class="upd-title">NEGATIVE yeni sürümü mevcut!</div>
    </div>
    <button id="negUpdDismiss" class="upd-close" title="Kapat" aria-label="Kapat">×</button>
  </div>
  <div id="negUpdSub" class="upd-sub">Mevcut sürüm: v{ver}</div>
  <div class="upd-actions">
    <button id="negUpdInstall" class="upd-btn primary" type="button">Şimdi Güncelle</button>
    <button id="negUpdOpen" class="upd-btn" type="button">GitHub'da Gör</button>
  </div>
</aside>
<script>
(()=>{{
const banner=document.getElementById('negUpdateBanner');
const titleEl=document.getElementById('negUpdTitle');
const subEl=document.getElementById('negUpdSub');
const installBtn=document.getElementById('negUpdInstall');
const openBtn=document.getElementById('negUpdOpen');
const dismissBtn=document.getElementById('negUpdDismiss');
let latestInfo=null,dismissedTag='';

function isEn(){{return (document.documentElement.lang||'tr')!=='tr';}}

dismissBtn.onclick=()=>{{
 banner.classList.remove('show');
 if(latestInfo?.tag)dismissedTag=latestInfo.tag;
}};

openBtn.onclick=()=>{{
 const url=latestInfo?.pageUrl||'https://github.com/sigmamen728-sudo/negative-browser/releases/latest';
 chrome.webview.postMessage('open '+url);
 banner.classList.remove('show');
}};

installBtn.onclick=()=>{{
 if(latestInfo?.setupUrl){{
  installBtn.disabled=true;
  installBtn.textContent=isEn()?'Downloading...':'İndiriliyor...';
  chrome.webview.postMessage('update-install '+latestInfo.setupUrl);
 }}else{{
  openBtn.click();
 }}
}};

window.NegativeUpdater={{
 currentVersion:'{ver}',
 onAvailable(raw){{
  try{{
   const info=JSON.parse(raw);
   if(!info||info.tag===dismissedTag)return;
   latestInfo=info;
   const en=isEn();
   banner.querySelector('.upd-badge').textContent=en?'✦ NEW GITHUB RELEASE':'✦ YENİ GITHUB SÜRÜMÜ';
   titleEl.textContent=en?('NEGATIVE '+info.latest+' is available!'):('NEGATIVE '+info.latest+' yeni sürümü çıktı!');
   subEl.textContent=en
    ?('Installed: v'+info.current+' · All your bookmarks, passwords & settings carry over.')
    :('Kurulu sürüm: v'+info.current+' · Güncellerken tüm bilgileriniz korunur.');
   installBtn.disabled=false;
   installBtn.textContent=info.setupUrl?(en?'Update Now':'Şimdi Güncelle'):(en?'Download':'İndir');
   openBtn.textContent=en?'View on GitHub':'GitHub’da Gör';
   banner.classList.add('show');
  }}catch{{}}
 }},
 onStatus(st){{
  const en=isEn();
  let msg='';
  if(st==='up-to-date')msg=en?('NEGATIVE is up to date (v{ver}).'):('NEGATIVE güncel (v{ver}).');
  else if(st==='offline')msg=en?'Could not check GitHub releases (check connection).':'GitHub sürüm kontrolü yapılamadı (bağlantıyı kontrol edin).';
  else if(st==='launching'){{
   banner.classList.remove('show');
   msg=en?'Installer downloaded — starting update...':'Güncelleme indirildi — kurulum başlatılıyor...';
  }}else if(st==='failed'){{
   installBtn.disabled=false;
   installBtn.textContent=en?'Update Now':'Şimdi Güncelle';
   msg=en?'Direct download failed — opening GitHub release page.':'Doğrudan indirme başarısız — GitHub sayfasından indirebilirsiniz.';
  }}
  if(msg){{
   const d=document.createElement('div');d.className='toast';d.textContent=msg;
   document.body.append(d);setTimeout(()=>d.remove(),2800);
  }}
 }},
 checkManual(){{
  chrome.webview.postMessage('update-check manual');
 }}
}};
}})();
</script>"#,
        ver = CURRENT_VERSION
    )
}
