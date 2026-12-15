//! Pure-Rust GitHub Release Update Checker & 1-Click Installer for NEGATIVE Browser.
//!
//! Checks `https://api.github.com/repos/sigmamen728-sudo/negative-browser/releases/latest`
//! (with automatic fallback to the rate-limit-free `/releases/latest` redirect URL),
//! compares semantic versions against `CARGO_PKG_VERSION`, and offers a 1-click upgrade.

use std::os::windows::process::CommandExt;
use std::process::Command;
use windows::Win32::Foundation::HWND;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
const LATEST_API_URL: &str =
    "https://api.github.com/repos/sigmamen728-sudo/negative-browser/releases/latest";
const RELEASES_PAGE_URL: &str =
    "https://github.com/sigmamen728-sudo/negative-browser/releases/latest";

/// Parses a version string like `v1.1.0` or `1.0.0-beta` into `(major, minor, patch, is_stable)`.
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
    let (Some(r), Some(l)) = (parse_semver(remote_tag), parse_semver(local_ver)) else {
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
        let Some(chars_str) = after_colon.strip_prefix('"') else {
            continue;
        };
        let mut out = String::new();
        let mut escaped = false;
        for ch in chars_str.chars() {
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

/// Rate-limit-free fallback: follow `releases/latest` redirect to extract `tag_name` & `html_url`.
fn fetch_latest_via_redirect(ua: &str) -> Option<(String, String, String)> {
    let out = Command::new("curl.exe")
        .args([
            "-fsSLI",
            "--max-time",
            "10",
            "-o",
            "NUL",
            "-w",
            "%{url_effective}",
            "-H",
            ua,
            RELEASES_PAGE_URL,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let eff = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    let tag = eff.rsplit("/releases/tag/").next()?.trim().to_owned();
    if tag.is_empty() || tag == eff {
        return None;
    }
    Some((tag, eff, String::new()))
}

/// Fetches `(tag_name, html_url, setup_url)` from GitHub Releases.
fn fetch_latest_release() -> Option<(String, String, String)> {
    let ua = format!("User-Agent: NEGATIVE-Browser/{CURRENT_VERSION}");
    if let Ok(o) = Command::new("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "10",
            "-H",
            "Accept: application/vnd.github+json",
            "-H",
            &ua,
            LATEST_API_URL,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        if o.status.success() {
            let body = String::from_utf8_lossy(&o.stdout);
            if let Some(tag) = extract_json_str(&body, "tag_name") {
                let page_url = extract_json_str(&body, "html_url")
                    .unwrap_or_else(|| RELEASES_PAGE_URL.to_owned());
                let setup_url = extract_windows_setup_url(&body).unwrap_or_default();
                return Some((tag, page_url, setup_url));
            }
        }
    }
    fetch_latest_via_redirect(&ua)
}

/// Spawns an asynchronous check against GitHub's latest release endpoint.
/// If `manual == true`, notifies the user even when already up to date or offline.
pub fn spawn_check(hwnd: HWND, manual: bool) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let Some((tag, page_url, setup_url)) = fetch_latest_release() else {
            if manual {
                crate::post(
                    HWND(hwnd_raw as *mut _),
                    crate::Event::UpdateCheckStatus("offline".to_owned()),
                );
            }
            return;
        };

        if is_newer(&tag, CURRENT_VERSION) {
            let clean_ver = tag.trim_start_matches(['v', 'V']);
            let payload = format!(
                "{{\"current\":{},\"latest\":{},\"tag\":{},\"setupUrl\":{},\"pageUrl\":{},\"manual\":{}}}",
                json_escape(CURRENT_VERSION),
                json_escape(clean_ver),
                json_escape(&tag),
                json_escape(&setup_url),
                json_escape(&page_url),
                if manual { "true" } else { "false" },
            );
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateAvailable(payload),
            );
        } else if manual {
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateCheckStatus(format!("up-to-date:{tag}")),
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

/// Shell UI banner, always-visible toolbar update badge, and manual check controls.
pub fn shell_bootstrap() -> String {
    format!(
        r#"<style>
#negUpdNavPill{{display:none;align-items:center;gap:5px;height:28px;padding:0 10px;border-radius:999px;font-size:11.5px;font-weight:700;white-space:nowrap;cursor:pointer;background:color-mix(in srgb,var(--accent,#ff6073) 22%,var(--surface,#1c1d28));color:var(--accent,#ff6073);border:1px solid color-mix(in srgb,var(--accent,#ff6073) 55%,transparent);box-shadow:0 0 14px color-mix(in srgb,var(--accent,#ff6073) 26%,transparent);transition:transform .16s ease,background .16s ease}}
#negUpdNavPill.show{{display:inline-flex}}
#negUpdNavPill:hover{{transform:translateY(-1px);background:var(--accent,#ff6073);color:var(--accent-text,#111)}}
#negUpdateBanner{{position:fixed;top:128px;right:16px;z-index:90;width:min(360px,92vw);padding:14px 16px;border-radius:var(--glass-rad,16px);background:color-mix(in srgb,var(--surface,#1c1d28) 94%,#0e1018);color:var(--ink,#f4f6fb);border:1px solid color-mix(in srgb,var(--accent,#ff6073) 55%,var(--border,#383a4a));box-shadow:0 22px 54px rgba(0,0,0,.52),inset 0 1px 0 rgba(255,255,255,.16);backdrop-filter:blur(22px);display:none;gap:10px;animation:enter .22s cubic-bezier(.22,1,.36,1)}}
#negUpdateBanner.show{{display:grid}}
.upd-top{{display:flex;align-items:flex-start;justify-content:space-between;gap:10px}}
.upd-badge{{display:inline-flex;align-items:center;gap:6px;font-size:11px;font-weight:700;padding:3px 9px;border-radius:999px;background:color-mix(in srgb,var(--accent) 22%,transparent);color:var(--accent)}}
.upd-title{{font-size:14px;font-weight:700;margin-top:5px;color:var(--ink)}}
.upd-sub{{font-size:12px;color:var(--muted);line-height:1.45}}
.upd-close{{width:24px;height:24px;border-radius:50%;display:grid;place-items:center;font-size:16px;color:var(--muted);padding:0}}
.upd-close:hover{{background:var(--hover);color:var(--ink)}}
.upd-actions{{display:flex;gap:8px;flex-wrap:wrap}}
.upd-btn{{padding:7px 13px;border-radius:10px;font-size:12px;font-weight:600;border:1px solid var(--border);background:var(--entry);color:var(--ink);cursor:pointer}}
.upd-btn:hover{{border-color:var(--accent)}}
.upd-btn.primary{{background:var(--accent);color:var(--accent-text,#111);border-color:var(--accent)}}
.upd-btn:disabled{{opacity:.6;cursor:default}}
#negUpdToast{{position:fixed;top:12px;left:50%;transform:translateX(-50%);z-index:9999;padding:8px 16px;border-radius:999px;font-size:12.5px;font-weight:600;background:color-mix(in srgb,var(--surface,#1c1d28) 95%,#0d0e14);color:var(--ink,#fff);border:1px solid color-mix(in srgb,var(--accent,#ff6073) 55%,var(--border,#444));box-shadow:0 10px 30px rgba(0,0,0,.45);display:none;pointer-events:none;white-space:nowrap}}
#negUpdToast.show{{display:block}}
.upd-inline-status{{font-size:12px;color:var(--muted);margin-left:6px}}
.upd-inline-status.ok{{color:#6ee7b7}}
.upd-inline-status.warn{{color:var(--accent,#ff6073)}}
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
<div id="negUpdToast" role="status" aria-live="polite"></div>
<script>
(()=>{{
const banner=document.getElementById('negUpdateBanner');
const titleEl=document.getElementById('negUpdTitle');
const subEl=document.getElementById('negUpdSub');
const installBtn=document.getElementById('negUpdInstall');
const openBtn=document.getElementById('negUpdOpen');
const dismissBtn=document.getElementById('negUpdDismiss');
const toastEl=document.getElementById('negUpdToast');
let latestInfo=null,dismissedTag='',bannerUsesOverlay=false,toastTimer=null;
let activeCheckBtn=null,activeStatusEl=null;

function isEn(){{return (document.documentElement.lang||'tr')!=='tr';}}
function isShellFull(){{return document.body.classList.contains('home')||document.body.classList.contains('center-open');}}

function showToast(msg){{
 if(!msg)return;
 toastEl.textContent=msg;
 toastEl.classList.add('show');
 clearTimeout(toastTimer);
 toastTimer=setTimeout(()=>toastEl.classList.remove('show'),3400);
}}

function setInline(msg,cls){{
 if(activeCheckBtn){{
  activeCheckBtn.disabled=false;
  activeCheckBtn.textContent=activeCheckBtn.dataset.origLabel||(isEn()?'Check for updates':'Güncellemeleri denetle');
 }}
 const el=activeStatusEl||document.getElementById('negUpdInlineStatus');
 if(el){{
  el.textContent=msg;
  el.className='upd-inline-status'+(cls?' '+cls:'');
 }}
}}

function ensureNavPill(){{
 let pill=document.getElementById('negUpdNavPill');
 if(pill)return pill;
 const nav=document.querySelector('nav');
 if(!nav)return null;
 pill=document.createElement('button');
 pill.id='negUpdNavPill';
 pill.type='button';
 pill.onclick=()=>openBanner(true);
 const ram=document.getElementById('ram');
 if(ram&&ram.parentNode===nav)nav.insertBefore(pill,ram);
 else nav.appendChild(pill);
 return pill;
}}

function openBanner(forceOverlay){{
 if(!latestInfo)return;
 if(forceOverlay||!isShellFull()){{
  bannerUsesOverlay=true;
  chrome.webview.postMessage('overlay');
 }}else{{
  bannerUsesOverlay=false;
 }}
 banner.classList.add('show');
}}

function closeBanner(rememberDismiss){{
 banner.classList.remove('show');
 if(rememberDismiss&&latestInfo?.tag)dismissedTag=latestInfo.tag;
 if(bannerUsesOverlay){{
  bannerUsesOverlay=false;
  chrome.webview.postMessage('dismiss');
 }}
}}

dismissBtn.onclick=()=>closeBanner(true);

openBtn.onclick=()=>{{
 const url=latestInfo?.pageUrl||'https://github.com/sigmamen728-sudo/negative-browser/releases/latest';
 closeBanner(false);
 chrome.webview.postMessage('open '+url);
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

// Periodic background check every 30 minutes
setInterval(()=>{{try{{chrome.webview.postMessage('update-check');}}catch{{}}}},30*60*1000);

window.NegativeUpdater={{
 currentVersion:'{ver}',
 getLatest(){{return latestInfo;}},
 onAvailable(raw){{
  try{{
   const info=JSON.parse(raw);
   if(!info)return;
   latestInfo=info;
   const en=isEn();
   const pill=ensureNavPill();
   if(pill){{
    pill.textContent=en?('✦ Update v'+info.latest):('✦ Güncelle v'+info.latest);
    pill.title=en?('NEGATIVE v'+info.latest+' is available on GitHub'):('NEGATIVE v'+info.latest+' yeni sürümü GitHub’da mevcut');
    pill.classList.add('show');
   }}
   banner.querySelector('.upd-badge').textContent=en?'✦ NEW GITHUB RELEASE':'✦ YENİ GITHUB SÜRÜMÜ';
   titleEl.textContent=en?('NEGATIVE v'+info.latest+' is available!'):('NEGATIVE v'+info.latest+' yeni sürümü çıktı!');
   subEl.textContent=en
    ?('Installed: v'+info.current+' · All your bookmarks, passwords & settings carry over.')
    :('Kurulu sürüm: v'+info.current+' · Güncellerken tüm bilgileriniz korunur.');
   installBtn.disabled=false;
   installBtn.textContent=info.setupUrl?(en?'Update Now':'Şimdi Güncelle'):(en?'Download':'İndir');
   openBtn.textContent=en?'View on GitHub':'GitHub’da Gör';
   const msg=en?('✦ New version available: v'+info.latest):('✦ Yeni sürüm mevcut: v'+info.latest);
   setInline(msg,'warn');
   if(info.manual||info.tag!==dismissedTag){{
    if(info.manual||isShellFull()){{
     openBanner(Boolean(info.manual&&!isShellFull()));
    }}else{{
     showToast(msg);
    }}
   }}
  }}catch{{}}
 }},
 onStatus(st){{
  const en=isEn();
  let msg='',cls='';
  if(st==='up-to-date'||st.startsWith('up-to-date:')){{
   msg=en?('✓ NEGATIVE is up to date (v{ver})'):('✓ NEGATIVE güncel (v{ver})');
   cls='ok';
  }}else if(st==='offline'){{
   msg=en?'Could not check GitHub releases (check connection).':'GitHub sürüm kontrolü yapılamadı (bağlantıyı kontrol edin).';
   cls='warn';
  }}else if(st==='launching'){{
   closeBanner(false);
   msg=en?'Installer downloaded — starting update...':'Güncelleme indirildi — kurulum başlatılıyor...';
   cls='ok';
  }}else if(st==='failed'){{
   installBtn.disabled=false;
   installBtn.textContent=en?'Update Now':'Şimdi Güncelle';
   msg=en?'Direct download failed — use View on GitHub.':'Doğrudan indirme başarısız — GitHub’dan indirebilirsiniz.';
   cls='warn';
  }}
  setInline(msg,cls);
  showToast(msg);
 }},
 checkManual(btnEl,statusEl){{
  dismissedTag='';
  activeCheckBtn=btnEl||null;
  activeStatusEl=statusEl||null;
  const en=isEn();
  if(activeCheckBtn){{
   if(!activeCheckBtn.dataset.origLabel)activeCheckBtn.dataset.origLabel=activeCheckBtn.textContent;
   activeCheckBtn.disabled=true;
   activeCheckBtn.textContent=en?'Checking...':'Kontrol ediliyor...';
  }}
  const el=activeStatusEl||document.getElementById('negUpdInlineStatus');
  if(el){{el.textContent=en?'Checking GitHub...':'GitHub kontrol ediliyor...';el.className='upd-inline-status';}}
  showToast(en?'Checking for updates...':'Güncellemeler denetleniyor...');
  chrome.webview.postMessage('update-check manual');
 }}
}};
}})();
</script>"#,
        ver = CURRENT_VERSION
    )
}
