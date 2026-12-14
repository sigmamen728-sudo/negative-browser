use std::cell::Cell;
use std::rc::Rc;

use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, take_pwstr, WebResourceRequestedEventHandler};
use windows::{core::{w, PCWSTR, PWSTR}, Win32::System::Com::IStream};

const ADS: &[&str] = &["doubleclick.net", "googlesyndication.com", "adnxs.com", "criteo.com", "rubiconproject.com",
    "googleadservices.com", "googletagservices.com", "smartadserver.com", "media.net", "adsrvr.org", "zedo.com",
    "taboola.com", "outbrain.com", "mgid.com", "propellerads.com", "popads.net", "exoclick.com", "moatads.com", "ads.yahoo.com"];
const TRACKERS: &[&str] = &["google-analytics.com", "scorecardresearch.com", "hotjar.com", "quantserve.com", "clarity.ms",
    "googletagmanager.com", "facebook.net", "ads-twitter.com", "analytics.twitter.com", "tiktok.com", "pinterest.com",
    "mixpanel.com", "segment.io", "amplitude.com", "snowplowanalytics.com", "fullstory.com", "chartbeat.com", "chartbeat.net",
    "bluekai.com", "krxd.net", "adform.net", "bat.bing.com", "mc.yandex.ru", "ads.linkedin.com", "snap.licdn.com", "clicktale.net",
    "crazyegg.com", "mouseflow.com"];

#[derive(Default)]
pub struct Options {
    pub blocking: Cell<u8>,
    pub lazy_images: Cell<bool>,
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
        let Some(args) = args.filter(|_| flags != 0) else { return Ok(()) };
        let mut context = COREWEBVIEW2_WEB_RESOURCE_CONTEXT::default();
        args.ResourceContext(&mut context)?;
        if !matches!(context, COREWEBVIEW2_WEB_RESOURCE_CONTEXT_SCRIPT |
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_IMAGE | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_XML_HTTP_REQUEST |
            COREWEBVIEW2_WEB_RESOURCE_CONTEXT_FETCH | COREWEBVIEW2_WEB_RESOURCE_CONTEXT_PING) {
            return Ok(());
        }
        let request = args.Request()?;
        let headers = request.Headers()?;
        let mut value = PWSTR::null();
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
        args.SetResponse(&response)?;
        Ok(())
    }));
    let mut token = 0;
    if core.add_WebResourceRequested(&handler, &mut token).is_err() { return }
    for domain in ADS.iter().chain(TRACKERS) {
        for pattern in [format!("*://{domain}/*"), format!("*://*.{domain}/*"),
            format!("*://{domain}:*/*"), format!("*://*.{domain}:*/*")] {
            let pattern: Vec<_> = pattern.encode_utf16().chain(Some(0)).collect();
            let _ = core.AddWebResourceRequestedFilter(PCWSTR(pattern.as_ptr()), COREWEBVIEW2_WEB_RESOURCE_CONTEXT_ALL);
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
