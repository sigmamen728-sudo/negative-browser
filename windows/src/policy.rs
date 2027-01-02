use std::time::Duration;
use url::Url;

pub const SAMPLE_INTERVAL: Duration = Duration::from_secs(10);
pub const SLOW_NAVIGATION: Duration = Duration::from_secs(3);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Saver {
    #[default]
    Off,
    Balanced,
    Aggressive,
    Capacity,
}

impl Saver {
    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::Balanced => "Balanced",
            Self::Aggressive => "Aggressive",
            Self::Capacity => "Capacity",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::Balanced,
            Self::Balanced => Self::Aggressive,
            Self::Aggressive => Self::Capacity,
            Self::Capacity => Self::Off,
        }
    }

    pub fn delay(self, pressured: bool) -> Option<Duration> {
        let seconds = match (self, pressured) {
            (Self::Off, _) => return None,
            (Self::Balanced, false) => 300,
            (Self::Balanced, true) | (Self::Aggressive, false) => 120,
            (Self::Aggressive, true) => 45,
            (Self::Capacity, true) => 90,
            (Self::Capacity, false) => return None,
        };
        Some(Duration::from_secs(seconds))
    }
}

pub fn web_url(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https") && url.host().is_some()
        && url.username().is_empty() && url.password().is_none()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchEngine {
    #[default]
    Google,
    Bing,
    DuckDuckGo,
    Brave,
    Yandex,
    Startpage,
    Yahoo,
}

impl SearchEngine {
    pub fn from_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "bing" => Self::Bing,
            "duckduckgo" | "ddg" => Self::DuckDuckGo,
            "brave" => Self::Brave,
            "yandex" => Self::Yandex,
            "startpage" => Self::Startpage,
            "yahoo" => Self::Yahoo,
            _ => Self::Google,
        }
    }

    pub fn base_url_and_param(self) -> (&'static str, &'static str) {
        match self {
            Self::Google => ("https://www.google.com/search", "q"),
            Self::Bing => ("https://www.bing.com/search", "q"),
            Self::DuckDuckGo => ("https://duckduckgo.com/", "q"),
            Self::Brave => ("https://search.brave.com/search", "q"),
            Self::Yandex => ("https://yandex.com/search/", "text"),
            Self::Startpage => ("https://www.startpage.com/do/search", "q"),
            Self::Yahoo => ("https://search.yahoo.com/search", "p"),
        }
    }

    pub fn home_url(self) -> &'static str {
        match self {
            Self::Google => "https://www.google.com/",
            Self::Bing => "https://www.bing.com/",
            Self::DuckDuckGo => "https://duckduckgo.com/",
            Self::Brave => "https://search.brave.com/",
            Self::Yandex => "https://yandex.com/",
            Self::Startpage => "https://www.startpage.com/",
            Self::Yahoo => "https://search.yahoo.com/",
        }
    }
}

pub fn destination(input: &str) -> Result<Url, &'static str> {
    destination_with_engine(input, SearchEngine::Google)
}

pub fn destination_with_engine(input: &str, engine: SearchEngine) -> Result<Url, &'static str> {
    let input = input.trim();
    if input.is_empty() || input.chars().any(char::is_control) {
        return Err("Enter a web address or search terms.");
    }
    if let Ok(url) = Url::parse(input) {
        if web_url(&url) {
            return Ok(url);
        }
        if matches!(url.scheme(), "http" | "https") || input.contains("://") {
            return Err("Only HTTP and HTTPS addresses without embedded credentials are supported.");
        }
    }
    if !input.chars().any(char::is_whitespace) {
        let host = input.split(['/', '?', '#']).next().unwrap_or_default();
        let host_lower = host.to_ascii_lowercase();
        if host_lower.contains('.') || host_lower.starts_with('[') || host_lower == "localhost"
            || host_lower.starts_with("localhost:")
        {
            let is_local = host_lower == "localhost"
                || host_lower.starts_with("localhost:")
                || host_lower == "127.0.0.1"
                || host_lower.starts_with("127.0.0.1:")
                || host_lower == "[::1]"
                || host_lower.starts_with("[::1]:");
            let scheme = if is_local { "http" } else { "https" };
            if let Ok(url) = Url::parse(&format!("{scheme}://{input}")) {
                if web_url(&url) {
                    return Ok(url);
                }
            }
            return Err("That web address is invalid.");
        }
    }
    let (base, param) = engine.base_url_and_param();
    let mut url = Url::parse(base).expect("constant URL is valid");
    url.query_pairs_mut().append_pair(param, input);
    Ok(url)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_addresses_and_encodes_search_terms() {
        assert_eq!(destination("example.org/path").unwrap().as_str(), "https://example.org/path");
        assert_eq!(destination("localhost:9000").unwrap().port(), Some(9000));
        assert_eq!(destination("http://127.0.0.1:9000/").unwrap().scheme(), "http");
        assert_eq!(destination("a & b").unwrap().query_pairs().next().unwrap().1, "a & b");
        assert_eq!(
            destination_with_engine("rust", SearchEngine::Bing).unwrap().as_str(),
            "https://www.bing.com/search?q=rust"
        );
        assert_eq!(
            destination_with_engine("rust", SearchEngine::DuckDuckGo).unwrap().as_str(),
            "https://duckduckgo.com/?q=rust"
        );
        assert!(destination("https://user@example.org/").is_err());
        assert!(destination("file:///example.org/").is_err());
        assert!(!web_url(&Url::parse("javascript:alert(1)").unwrap()));
    }

    #[test]
    fn pressure_accelerates_only_enabled_profiles() {
        assert_eq!(Saver::Off.delay(true), None);
        for saver in [Saver::Balanced, Saver::Aggressive] {
            assert!(saver.delay(true) < saver.delay(false));
        }
        assert!(Saver::Aggressive.delay(true) < Saver::Balanced.delay(true));
    }
}
