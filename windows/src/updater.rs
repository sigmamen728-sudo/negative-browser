//! Pure-Rust GitHub Release Update Checker & 1-Click Installer for NEGATIVE Browser.
//!
//! Checks `https://api.github.com/repos/sigmamen728-sudo/negative-browser/releases/latest`
//! (with automatic fallback to the rate-limit-free `/releases/latest` redirect URL),
//! compares semantic versions against `CARGO_PKG_VERSION`, and offers a 1-click upgrade.

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
use std::process::Command;
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::HWND;

#[cfg(target_os = "windows")]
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

/// Finds the Windows Setup `.exe` `(browser_download_url, sha256_hex)` inside GitHub's `assets` array.
fn extract_windows_setup_asset(json: &str) -> Option<(String, String)> {
    let needle = "\"browser_download_url\"";
    let mut search = json;
    let mut offset = 0usize;
    while let Some(pos) = search.find(needle) {
        let abs = offset + pos;
        let slice = &json[abs..];
        if let Some(url) = extract_json_str(slice, "browser_download_url") {
            let lower = url.to_ascii_lowercase();
            if lower.starts_with("https://github.com/sigmamen728-sudo/negative-browser/releases/download/")
                && lower.ends_with(".exe")
            {
                // Search the entire JSON asset object `{ ... }` so key order changes never break SHA-256 lookup
                let obj_start = json[..abs].rfind('{').unwrap_or(0);
                let obj_end = json[abs..].find('}').map(|p| abs + p + 1).unwrap_or(json.len());
                let obj_slice = &json[obj_start..obj_end];
                let sha = extract_json_str(obj_slice, "digest")
                    .and_then(|d| d.strip_prefix("sha256:").map(str::to_ascii_lowercase))
                    .filter(|h| h.len() == 64 && h.bytes().all(|b| b.is_ascii_hexdigit()))
                    .unwrap_or_default();
                return Some((url, sha));
            }
        }
        offset = abs + needle.len();
        search = &json[offset..];
    }
    None
}

/// Pure-Rust FIPS 180-4 SHA-256 implementation for verifying downloaded update installers.
fn sha256_file(path: &std::path::Path) -> std::io::Result<String> {
    use std::io::Read;
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let compress = |h: &mut [u32; 8], block: &[u8; 64]| {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([block[4 * i], block[4 * i + 1], block[4 * i + 2], block[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        for (slot, delta) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(delta);
        }
    };
    let mut file = std::fs::File::open(path)?;
    let mut buf = [0u8; 8192];
    let mut rem = [0u8; 64];
    let mut rem_len = 0usize;
    let mut total_bits = 0u64;
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 { break; }
        total_bits = total_bits.wrapping_add((n as u64) * 8);
        let mut slice = &buf[..n];
        if rem_len > 0 {
            let take = (64 - rem_len).min(slice.len());
            rem[rem_len..rem_len + take].copy_from_slice(&slice[..take]);
            rem_len += take;
            slice = &slice[take..];
            if rem_len == 64 {
                compress(&mut h, &rem);
                rem_len = 0;
            }
        }
        while slice.len() >= 64 {
            let block: &[u8; 64] = slice[..64].try_into().unwrap();
            compress(&mut h, block);
            slice = &slice[64..];
        }
        if !slice.is_empty() {
            rem[..slice.len()].copy_from_slice(slice);
            rem_len = slice.len();
        }
    }
    rem[rem_len] = 0x80;
    rem_len += 1;
    if rem_len > 56 {
        rem[rem_len..64].fill(0);
        compress(&mut h, &rem);
        rem_len = 0;
    }
    rem[rem_len..56].fill(0);
    rem[56..64].copy_from_slice(&total_bits.to_be_bytes());
    compress(&mut h, &rem);
    let mut hex = String::with_capacity(64);
    for word in h {
        use std::fmt::Write as _;
        let _ = write!(hex, "{word:08x}");
    }
    Ok(hex)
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
#[cfg(target_os = "windows")]
fn fetch_latest_via_redirect(ua: &str) -> Option<(String, String, String, String)> {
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
    Some((tag, eff, String::new(), String::new()))
}

/// Fetches `(tag_name, html_url, setup_url, setup_sha256)` from GitHub Releases.
#[cfg(target_os = "windows")]
fn fetch_latest_release() -> Option<(String, String, String, String)> {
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
                let (setup_url, setup_sha) = extract_windows_setup_asset(&body).unwrap_or_default();
                return Some((tag, page_url, setup_url, setup_sha));
            }
        }
    }
    fetch_latest_via_redirect(&ua)
}

/// Spawns an asynchronous check against GitHub's latest release endpoint.
/// If `manual == true`, notifies the user even when already up to date or offline.
#[cfg(target_os = "windows")]
pub fn spawn_check(hwnd: HWND, manual: bool) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let Some((tag, page_url, setup_url, setup_sha)) = fetch_latest_release() else {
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
                "{{\"current\":{},\"latest\":{},\"tag\":{},\"setupUrl\":{},\"setupSha256\":{},\"pageUrl\":{},\"manual\":{}}}",
                json_escape(CURRENT_VERSION),
                json_escape(clean_ver),
                json_escape(&tag),
                json_escape(&setup_url),
                json_escape(&setup_sha),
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

/// Downloads the official Windows Setup `.exe` from GitHub Releases, verifies its
/// SHA-256 digest against the GitHub Release asset metadata, and only then launches it.
#[cfg(target_os = "windows")]
pub fn spawn_download_and_install(hwnd: HWND, arg: String) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let (setup_url, expected_sha) = match arg.split_once('\t') {
            Some((u, s)) => (u.trim().to_owned(), s.trim().to_ascii_lowercase()),
            None => (arg.trim().to_owned(), String::new()),
        };
        let lower = setup_url.to_ascii_lowercase();
        let valid_sha = expected_sha.len() == 64 && expected_sha.bytes().all(|b| b.is_ascii_hexdigit());
        if !valid_sha
            || !lower.starts_with("https://github.com/sigmamen728-sudo/negative-browser/releases/download/")
            || !lower.ends_with(".exe")
        {
            crate::post(
                HWND(hwnd_raw as *mut _),
                crate::Event::UpdateCheckStatus("hash-mismatch".to_owned()),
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
            match sha256_file(&dest) {
                Ok(actual) if actual == expected_sha => {
                    let _ = Command::new(&dest).spawn();
                    crate::post(
                        HWND(hwnd_raw as *mut _),
                        crate::Event::UpdateCheckStatus("launching".to_owned()),
                    );
                }
                _ => {
                    let _ = std::fs::remove_file(&dest);
                    crate::post(
                        HWND(hwnd_raw as *mut _),
                        crate::Event::UpdateCheckStatus("hash-mismatch".to_owned()),
                    );
                }
            }
        } else {
            let _ = std::fs::remove_file(&dest);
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
 if(latestInfo?.setupUrl&&latestInfo?.setupSha256){{
  installBtn.disabled=true;
  installBtn.textContent=isEn()?'Downloading & verifying...':'İndiriliyor ve doğrulanıyor...';
  chrome.webview.postMessage('update-install '+latestInfo.setupUrl+'\t'+latestInfo.setupSha256);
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
  }}else if(st==='hash-mismatch'){{
   installBtn.disabled=false;
   installBtn.textContent=en?'Update Now':'Şimdi Güncelle';
   msg=en?'SHA-256 verification failed — download cancelled for safety.':'SHA-256 doğrulaması başarısız — güvenlik için iptal edildi.';
   cls='warn';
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
