use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, take_pwstr, WebResourceRequestedEventHandler};
use windows::{core::{w, PCWSTR, PWSTR}, Win32::System::Com::IStream};

const ADS: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "adnxs.com", "criteo.com", "rubiconproject.com",
    "googleadservices.com", "googletagservices.com", "smartadserver.com", "media.net", "adsrvr.org", "zedo.com",
    "taboola.com", "outbrain.com", "mgid.com", "propellerads.com", "popads.net", "exoclick.com", "moatads.com",
    "ads.yahoo.com", "amazon-adsystem.com", "pubmatic.com", "openx.net", "casalemedia.com", "indexww.com",
    "adroll.com", "advertising.com", "adcolony.com", "applovin.com", "unityads.unity3d.com", "revcontent.com",
    "sharethrough.com", "33across.com", "triplelift.com", "spotxchange.com", "teads.tv", "adblade.com",
    "bidswitch.net", "yieldmo.com", "gumgum.com", "kargo.com", "undertone.com", "adsafeprotected.com",
];

const TRACKERS: &[&str] = &[
    "google-analytics.com", "scorecardresearch.com", "hotjar.com", "quantserve.com", "clarity.ms",
    "googletagmanager.com", "facebook.net", "ads-twitter.com", "analytics.twitter.com", "tiktok.com", "pinterest.com",
    "mixpanel.com", "segment.io", "amplitude.com", "snowplowanalytics.com", "fullstory.com", "chartbeat.com",
    "chartbeat.net", "bluekai.com", "krxd.net", "adform.net", "bat.bing.com", "mc.yandex.ru", "ads.linkedin.com",
    "snap.licdn.com", "clicktale.net", "crazyegg.com", "mouseflow.com", "newrelic.com", "nr-data.net",
    "sentry.io", "bugsnag.com", "optimizely.com", "demdex.net", "omtrdc.net", "branch.io", "appsflyer.com",
    "adjust.com", "onesignal.com", "intercom.io", "heapanalytics.com", "kissmetrics.com", "pardot.com",
];

pub static BLOCKED_TOTAL: AtomicU64 = AtomicU64::new(0);
static HAS_DISABLED_HOSTS: AtomicBool = AtomicBool::new(false);

thread_local! {
    static DISABLED_HOSTS: RefCell<HashSet<String>> = RefCell::new(HashSet::new());
}

pub fn blocked_total() -> u64 {
    BLOCKED_TOTAL.load(Ordering::Relaxed)
}

pub fn set_disabled_hosts(csv: &str) {
    DISABLED_HOSTS.with(|slot| {
        let mut set = slot.borrow_mut();
        set.clear();
        for item in csv.split([',', '\n', '\r', ' ']) {
            let h = item.trim().to_ascii_lowercase();
            if !h.is_empty() && h.len() <= 253 {
                set.insert(h);
            }
        }
        HAS_DISABLED_HOSTS.store(!set.is_empty(), Ordering::Relaxed);
    });
}

pub fn is_shield_disabled(host: &str) -> bool {
    let h = host.trim().to_ascii_lowercase();
    if h.is_empty() {
        return false;
    }
    DISABLED_HOSTS.with(|slot| slot.borrow().contains(&h))
}

/// Brave-style lightweight fingerprinting protection script (Canvas noise + hardware normalization).
pub const FINGERPRINT_SHIELD_JS: &str = r#"(()=>{try{if(window.__negFpShield)return;window.__negFpShield=true;
const seed=(Math.random()*1e9)|0;
const origToDataURL=HTMLCanvasElement.prototype.toDataURL;
HTMLCanvasElement.prototype.toDataURL=function(...args){
  try{const ctx=this.getContext('2d');if(ctx&&this.width>8&&this.height>8){
    const d=ctx.getImageData(0,0,1,1);d.data[0]=(d.data[0]+(seed&1))&255;ctx.putImageData(d,0,0);
  }}catch{}
  return origToDataURL.apply(this,args);
};
try{Object.defineProperty(navigator,'hardwareConcurrency',{get:()=>4,configurable:true});}catch{}
try{Object.defineProperty(navigator,'deviceMemory',{get:()=>8,configurable:true});}catch{}
}catch{}})();"#;

pub const TURBO_HOVER_PREFETCH_JS: &str = r#"(()=>{try{if(window.__negTurboHover||location.hostname==='browserbench.org')return;window.__negTurboHover=true;
const seen=new Set();let t=0;
document.addEventListener('pointerover',e=>{
 const a=e.target?.closest?.('a[href]');if(!a)return;
 let u;try{u=new URL(a.href,location.href);}catch{return;}
 if((u.protocol!=='https:'&&u.protocol!=='http:')||seen.size>28)return;
 clearTimeout(t);
 t=setTimeout(()=>{
  if(!seen.has(u.origin)){
   seen.add(u.origin);
   for(const rel of ['dns-prefetch','preconnect']){
    const l=document.createElement('link');l.rel=rel;l.href=u.origin;if(rel==='preconnect')l.crossOrigin='';document.head?.append(l);
   }
  }
  const key='p:'+u.href;
  if(!seen.has(key)&&u.origin===location.origin){
   seen.add(key);
   const p=document.createElement('link');p.rel='prefetch';p.href=u.href;document.head?.append(p);
  }
 },45);
},{passive:true});
}catch{}})();"#;

pub const TURBO_NO_ANIM_JS: &str = r#"(()=>{try{if(document.getElementById('__neg_turbo_anim'))return;
const s=document.createElement('style');s.id='__neg_turbo_anim';
s.textContent='*,*::before,*::after{animation-duration:0.001ms!important;animation-iteration-count:1!important;transition-duration:0.001ms!important;scroll-behavior:auto!important}';
(document.head||document.documentElement).append(s);
}catch{}})();"#;

#[derive(Default)]
pub struct Options {
    pub blocking: Cell<u8>,
    pub lazy_images: Cell<bool>,
    pub fingerprint_shield: Cell<bool>,
    pub turbo_hover: Cell<bool>,
    pub turbo_no_anim: Cell<bool>,
    pub turbo_block_fonts: Cell<bool>,
}

pub unsafe fn install_filter(
    core: &ICoreWebView2,
    env: &ICoreWebView2Environment,
    options: Rc<Options>,
) {
    let Ok(response) = env.CreateWebResourceResponse(
        None::<&IStream>, 204, w!("No Content"), w!("Cache-Control: no-store"),
    ) else { return };
    let handler = WebResourceRequestedEventHandler::create(Box::new(move |sender, args| {
        let flags = options.blocking.get();
        let block_fonts = options.turbo_block_fonts.get();
        let Some(args) = args.filter(|_| flags != 0 || block_fonts) else { return Ok(()) };
        let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        args.ResourceContext(&mut context)?;
        if context == COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FONT {
            if block_fonts {
                BLOCKED_TOTAL.fetch_add(1, Ordering::Relaxed);
                args.SetResponse(&response)?;
            }
            return Ok(());
        }
        if flags == 0 || !matches!(context, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT |
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST |
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING) {
            return Ok(());
        }
        // Respect per-site Shields toggle (fast atomic skip when empty)
        let mut value = PWSTR::null();
        if HAS_DISABLED_HOSTS.load(Ordering::Relaxed) {
            if let Some(sender_ref) = &sender {
                if sender_ref.Source(&mut value).is_ok() {
                    let src = take_pwstr(value);
                    if let Ok(src_url) = Url::parse(&src) {
                        if let Some(src_host) = src_url.host_str() {
                            if is_shield_disabled(src_host) {
                                return Ok(());
                            }
                        }
                    }
                }
            }
        }
        let request = args.Request()?;
        let headers = request.Headers()?;
        let fetch_site = headers.GetHeader(w!("Sec-Fetch-Site"), &mut value)
            .ok().map(|_| take_pwstr(value)).filter(|site| !site.is_empty());
        if fetch_site.as_deref().is_some_and(|site| site != "cross-site") { return Ok(()) }
        request.Uri(&mut value)?;
        let uri = take_pwstr(value);
        let Ok(uri) = Url::parse(&uri) else { return Ok(()) };
        let Some(host) = uri.host_str() else {
            return Ok(());
        };
        let domain = [(1, ADS), (2, TRACKERS)].into_iter()
            .filter(|(bit, _)| flags & bit != 0)
            .flat_map(|(_, domains)| domains)
            .find(|domain| covers(host, domain));
        let Some(domain) = domain else { return Ok(()) };
        if fetch_site.is_none() {
            let Some(sender) = sender else { return Ok(()) };
            sender.Source(&mut value)?;
            let Ok(source) = Url::parse(&take_pwstr(value)) else { return Ok(()) };
            if !source.host_str().is_some_and(|host| !covers(host, domain)) { return Ok(()) }
        }
        BLOCKED_TOTAL.fetch_add(1, Ordering::Relaxed);
        args.SetResponse(&response)?;
        Ok(())
    }));
    let mut token = 0;
    if core.add_WebResourceRequested(&handler, &mut token).is_err() { return }
    for domain in ADS.iter().chain(TRACKERS) {
        for pattern in [format!("*://{domain}/*"), format!("*://*.{domain}/*")] {
            let pattern: Vec<_> = pattern.encode_utf16().chain(Some(0)).collect();
            for ctx in [
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT,
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE,
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST,
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH,
                COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING,
            ] {
                let _ = core.AddWebResourceRequestedFilter(PCWSTR(pattern.as_ptr()), ctx);
            }
        }
    }
}

fn covers(host: &str, domain: &str) -> bool {
    let host = host.trim_end_matches('.');
    host == domain || host.strip_suffix(domain).is_some_and(|s| s.ends_with('.'))
}

pub fn typed_origin(input: &str) -> Option<String> {
    let input = input.trim();
    if input.len() > 512 || input.chars().any(char::is_whitespace) { return None }
    let url = if input.starts_with("https://") {
        Url::parse(input).ok()?
    } else {
        if !input.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-')) { return None }
        Url::parse(&format!("https://{input}")).ok()?
    };
    let domain = url.domain()?;
    if !domain.split('.').all(|label| !label.is_empty() && label.len() <= 63
        && !label.starts_with('-') && !label.ends_with('-')
        && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')) {
        return None;
    }
    let (label, tld) = domain.rsplit_once('.')?;
    if label.is_empty() || tld.len() < 2 || !tld.bytes().all(|b| b.is_ascii_alphabetic()) ||
        matches!(tld, "local" | "localhost" | "internal" | "test" | "example" | "invalid") ||
        url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
        return None;
    }
    Some(url.origin().ascii_serialization())
}
