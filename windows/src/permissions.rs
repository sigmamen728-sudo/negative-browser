//! Site permission rules shared by every page on the UI thread.
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use url::Url;
use webview2_com::{Microsoft::Web::WebView2::Win32::*, take_pwstr};
use windows::core::PWSTR;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice { Ask, Allow, Deny }

#[derive(Default)]
pub struct Rules {
    pub defaults: HashMap<&'static str, Choice>,
    /// origin -> kind -> choice
    pub sites: HashMap<String, HashMap<&'static str, Choice>>,
    /// (tab_id, origin, kind) granted for the next request in that tab only
    pub once: HashSet<(u32, String, &'static str)>,
}

thread_local! {
    static RULES: RefCell<Rules> = RefCell::new(Rules::default());
}

pub const KINDS: [&str; 6] = ["camera", "mic", "geo", "notifications", "clipboard", "autoplay"];

fn kind_name(kind: COREWEBVIEW2_PERMISSION_KIND) -> Option<&'static str> {
    Some(match kind {
        COREWEBVIEW2_PERMISSION_KIND_CAMERA => "camera",
        COREWEBVIEW2_PERMISSION_KIND_MICROPHONE => "mic",
        COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION => "geo",
        COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS => "notifications",
        COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ => "clipboard",
        COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY => "autoplay",
        _ => return None,
    })
}

pub fn kind(kind: &str) -> Option<COREWEBVIEW2_PERMISSION_KIND> {
    Some(match kind {
        "camera" => COREWEBVIEW2_PERMISSION_KIND_CAMERA,
        "mic" => COREWEBVIEW2_PERMISSION_KIND_MICROPHONE,
        "geo" => COREWEBVIEW2_PERMISSION_KIND_GEOLOCATION,
        "notifications" => COREWEBVIEW2_PERMISSION_KIND_NOTIFICATIONS,
        "clipboard" => COREWEBVIEW2_PERMISSION_KIND_CLIPBOARD_READ,
        "autoplay" => COREWEBVIEW2_PERMISSION_KIND_AUTOPLAY,
        _ => return None,
    })
}

pub fn state(choice: Choice) -> COREWEBVIEW2_PERMISSION_STATE {
    match choice {
        Choice::Allow => COREWEBVIEW2_PERMISSION_STATE_ALLOW,
        Choice::Deny => COREWEBVIEW2_PERMISSION_STATE_DENY,
        Choice::Ask => COREWEBVIEW2_PERMISSION_STATE_DEFAULT,
    }
}

fn choice(word: &str) -> Option<Choice> {
    match word {
        "allow" => Some(Choice::Allow),
        "deny" => Some(Choice::Deny),
        "ask" => Some(Choice::Ask),
        _ => None,
    }
}

fn normalize_origin(raw: &str) -> Option<String> {
    let origin = Url::parse(raw).ok()?.origin().ascii_serialization();
    if origin == "null" { None } else { Some(origin) }
}

/// Replaces the rules from the shell: `d=<kind> <choice>` defaults and `s=<origin> <kind> <choice>` site rules.
pub fn load(arg: &str) {
    if arg.len() > 200_000 { return }
    let mut rules = Rules::default();
    for (key, value) in url::form_urlencoded::parse(arg.as_bytes()) {
        let mut fields = value.split(' ');
        let mut apply = |origin: Option<String>, name: &str, choice: Choice| {
            let Some(name) = KINDS.iter().copied().find(|kind| *kind == name) else { return };
            match origin {
                Some(origin) => {
                    if let Some(norm) = normalize_origin(&origin) {
                        if rules.sites.len() < 400 || rules.sites.contains_key(&norm) {
                            rules.sites.entry(norm).or_default().insert(name, choice);
                        }
                    }
                }
                None => { rules.defaults.insert(name, choice); }
            }
        };
        match key.as_ref() {
            "d" => {
                if let (Some(name), Some(choice)) = (fields.next(), fields.next().and_then(choice)) { apply(None, name, choice); }
            }
            "s" => {
                if let (Some(origin), Some(name), Some(choice)) = (fields.next(), fields.next(), fields.next().and_then(choice)) { apply(Some(origin.to_owned()), name, choice); }
            }
            _ => {}
        }
    }
    RULES.with(|slot| *slot.borrow_mut() = rules);
}

pub fn decide(tab_id: u32, origin: &str, name: &'static str) -> Choice {
    RULES.with(|slot| {
        let mut rules = slot.borrow_mut();
        if rules.once.remove(&(tab_id, origin.to_owned(), name)) { return Choice::Allow; }
        rules.sites.get(origin).and_then(|site| site.get(name)).copied()
            .or_else(|| rules.defaults.get(name).copied()).unwrap_or(Choice::Ask)
    })
}

/// Returns the origin and kind of a request when the user has to be asked, after applying saved rules.
pub unsafe fn request(tab_id: u32, args: &ICoreWebView2PermissionRequestedEventArgs) -> Option<(String, &'static str)> {
    let mut value = COREWEBVIEW2_PERMISSION_KIND_UNKNOWN_PERMISSION;
    args.PermissionKind(&mut value).ok()?;
    let name = kind_name(value)?;
    let mut uri = PWSTR::null();
    args.Uri(&mut uri).ok()?;
    let origin = normalize_origin(&take_pwstr(uri))?;
    match decide(tab_id, &origin, name) {
        Choice::Ask => Some((origin, name)),
        other => { args.SetState(state(other)).ok()?; None }
    }
}

pub fn grant_once(tab_id: u32, origin: &str, name: &'static str) {
    if let Some(norm) = normalize_origin(origin) {
        RULES.with(|slot| { slot.borrow_mut().once.insert((tab_id, norm, name)); });
    }
}

pub fn clear_tab(tab_id: u32) {
    RULES.with(|slot| {
        slot.borrow_mut().once.retain(|(id, _, _)| *id != tab_id);
    });
}

/// For pushing rules into the profile, which otherwise keeps earlier "always allow" answers.
pub fn site_rules() -> Vec<(String, &'static str, Choice)> {
    RULES.with(|slot| {
        let rules = slot.borrow();
        rules.sites.iter().flat_map(|(origin, site)| site.iter().map(move |(name, choice)| (origin.clone(), *name, *choice))).collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_rules_override_defaults_and_one_time_grants_expire() {
        load("d=mic+deny&d=camera+ask&s=https%3A%2F%2Fexample.org+mic+allow&s=https%3A%2F%2Fexample.org+geo+deny&s=https%3A%2F%2Fbad.example+bogus+allow");
        assert_eq!(decide(1, "https://example.org", "mic"), Choice::Allow);
        assert_eq!(decide(1, "https://example.org", "geo"), Choice::Deny);
        assert_eq!(decide(1, "https://other.example", "mic"), Choice::Deny);
        assert_eq!(decide(1, "https://other.example", "camera"), Choice::Ask);
        assert_eq!(decide(1, "https://other.example", "clipboard"), Choice::Ask);
        assert_eq!(site_rules().len(), 2);
        grant_once(1, "https://once.example", "mic");
        assert_eq!(decide(2, "https://once.example", "mic"), Choice::Deny);
        assert_eq!(decide(1, "https://once.example", "mic"), Choice::Allow);
        assert_eq!(decide(1, "https://once.example", "mic"), Choice::Deny);
        grant_once(7, "https://once.example", "mic");
        clear_tab(7);
        assert_eq!(decide(7, "https://once.example", "mic"), Choice::Deny);
        assert_eq!(normalize_origin("file:///C:/test.html"), None);
        assert_eq!(normalize_origin("https://EXAMPLE.ORG:443/path"), Some("https://example.org".to_owned()));
    }
}
