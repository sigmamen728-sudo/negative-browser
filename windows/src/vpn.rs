//! Pure-Rust Local VPN / Encrypted Smart Tunnel & Per-Website Auto-VPN Engine.
//!
//! Runs a lightweight local HTTP/HTTPS CONNECT proxy on `127.0.0.1:<ephemeral_port>`.
//! - When VPN is OFF and the target host is NOT in `auto_sites`: direct native TCP passthrough.
//! - When Global VPN is ON **or** the target host matches any entry in `auto_sites`:
//!   - `SmartTunnel` mode: resolves via Cloudflare DNS-over-HTTPS (`1.1.1.1`) and applies
//!     pure-Rust TLS ClientHello fragmentation (DPI bypass) with zero external servers.
//!   - `CustomProxy` mode: forwards through a user-configured upstream HTTP/HTTPS proxy
//!     (e.g. Cloudflare WARP local proxy `127.0.0.1:40000` or any custom `host:port`).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VpnMode {
    SmartTunnel,
    CustomProxy,
}

#[derive(Clone, Debug)]
pub struct VpnConfig {
    pub global_enabled: bool,
    pub mode: VpnMode,
    pub upstream: String,
    pub auto_sites: Vec<String>,
}

impl Default for VpnConfig {
    fn default() -> Self {
        Self {
            global_enabled: false,
            mode: VpnMode::SmartTunnel,
            upstream: String::new(),
            auto_sites: Vec::new(),
        }
    }
}

pub struct VpnEngine {
    pub port: u16,
    config: Arc<RwLock<VpnConfig>>,
    tunneled_count: Arc<AtomicU64>,
    doh_cache: Arc<RwLock<HashMap<String, (IpAddr, Instant)>>>,
}

impl VpnEngine {
    pub fn start() -> std::io::Result<Self> {
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let config = Arc::new(RwLock::new(VpnConfig::default()));
        let tunneled_count = Arc::new(AtomicU64::new(0));
        let doh_cache: Arc<RwLock<HashMap<String, (IpAddr, Instant)>>> =
            Arc::new(RwLock::new(HashMap::new()));

        let cfg_clone = config.clone();
        let cnt_clone = tunneled_count.clone();
        let cache_clone = doh_cache.clone();

        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let cfg = cfg_clone.clone();
                let cnt = cnt_clone.clone();
                let cache = cache_clone.clone();
                std::thread::spawn(move || {
                    let _ = handle_client(stream, &cfg, &cnt, &cache);
                });
            }
        });

        Ok(Self {
            port,
            config,
            tunneled_count,
            doh_cache,
        })
    }

    pub fn update_config(&self, next: VpnConfig) {
        if let Ok(mut guard) = self.config.write() {
            *guard = next;
        }
    }

    pub fn config(&self) -> VpnConfig {
        self.config
            .read()
            .map(|g| g.clone())
            .unwrap_or_default()
    }

    pub fn tunneled_connections(&self) -> u64 {
        self.tunneled_count.load(Ordering::Relaxed)
    }

    pub fn is_auto_host(&self, host: &str) -> bool {
        let cfg = self.config();
        host_matches_list(host, &cfg.auto_sites)
    }

    pub fn should_tunnel_host(&self, host: &str) -> (bool, bool) {
        let cfg = self.config();
        let auto = host_matches_list(host, &cfg.auto_sites);
        (cfg.global_enabled || auto, auto)
    }
}

pub fn normalize_domain(raw: &str) -> Option<String> {
    let mut s = raw.trim().to_ascii_lowercase();
    if let Some(rest) = s.strip_prefix("https://") {
        s = rest.to_owned();
    } else if let Some(rest) = s.strip_prefix("http://") {
        s = rest.to_owned();
    }
    if let Some((h, _)) = s.split_once('/') {
        s = h.to_owned();
    }
    if let Some((h, _)) = s.split_once(':') {
        s = h.to_owned();
    }
    s = s.trim_start_matches("*.").trim_start_matches("www.").trim_matches('.').to_owned();
    if s.is_empty()
        || s.len() > 253
        || !s.contains('.')
        || !s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'))
    {
        return None;
    }
    Some(s)
}

pub fn host_matches_list(host: &str, list: &[String]) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let h = h.trim_end_matches('.');
    if h.is_empty() {
        return false;
    }
    list.iter().any(|rule| {
        h == rule.as_str()
            || h.strip_suffix(rule.as_str())
                .is_some_and(|prefix| prefix.ends_with('.'))
    })
}

fn resolve_doh(
    host: &str,
    cache: &Arc<RwLock<HashMap<String, (IpAddr, Instant)>>>,
) -> Option<IpAddr> {
    if let Ok(ip) = host.parse::<IpAddr>() {
        return Some(ip);
    }
    if let Ok(guard) = cache.read() {
        if let Some((ip, exp)) = guard.get(host) {
            if *exp > Instant::now() {
                return Some(*ip);
            }
        }
    }
    // Query Cloudflare DoH JSON API using its direct IP (1.1.1.1) so ISP DNS is bypassed completely.
    let url = format!("https://1.1.1.1/dns-query?name={host}&type=A");
    let out = Command::new("curl.exe")
        .args([
            "-fsSL",
            "--max-time",
            "5",
            "-H",
            "accept: application/dns-json",
            &url,
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let body = String::from_utf8_lossy(&out.stdout);
    // Extract first valid IPv4 "data":"x.x.x.x" inside "Answer"
    let answer_pos = body.find("\"Answer\"")?;
    let mut rest = &body[answer_pos..];
    while let Some(pos) = rest.find("\"data\"") {
        rest = &rest[pos + 6..];
        let after = rest.trim_start().strip_prefix(':')?.trim_start();
        if let Some(s) = after.strip_prefix('"') {
            if let Some(end) = s.find('"') {
                let candidate = &s[..end];
                if let Ok(ip) = candidate.parse::<IpAddr>() {
                    if let Ok(mut guard) = cache.write() {
                        if guard.len() > 512 {
                            guard.clear();
                        }
                        guard.insert(host.to_owned(), (ip, Instant::now() + Duration::from_secs(600)));
                    }
                    return Some(ip);
                }
            }
        }
    }
    None
}

fn connect_target(
    host: &str,
    port: u16,
    use_doh: bool,
    cache: &Arc<RwLock<HashMap<String, (IpAddr, Instant)>>>,
) -> std::io::Result<TcpStream> {
    if use_doh {
        if let Some(ip) = resolve_doh(host, cache) {
            let addr = SocketAddr::new(ip, port);
            if let Ok(stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(8)) {
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
        }
    }
    let addrs: Vec<SocketAddr> = (host, port).to_socket_addrs()?.collect();
    let mut last_err = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, Duration::from_secs(8)) {
            Ok(stream) => {
                let _ = stream.set_nodelay(true);
                return Ok(stream);
            }
            Err(e) => last_err = Some(e),
        }
    }
    Err(last_err.unwrap_or_else(|| std::io::Error::new(std::io::ErrorKind::NotFound, "resolve failed")))
}

fn read_http_headers(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    let mut buf = Vec::with_capacity(2048);
    let mut chunk = [0u8; 1024];
    let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.len() >= 32_768 {
            break;
        }
    }
    let _ = stream.set_read_timeout(None);
    Ok(buf)
}

fn handle_client(
    mut client: TcpStream,
    config: &Arc<RwLock<VpnConfig>>,
    tunneled_count: &Arc<AtomicU64>,
    doh_cache: &Arc<RwLock<HashMap<String, (IpAddr, Instant)>>>,
) -> std::io::Result<()> {
    let _ = client.set_nodelay(true);
    let req = read_http_headers(&mut client)?;
    if req.is_empty() {
        return Ok(());
    }
    let header_end = req
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .map(|p| p + 4)
        .unwrap_or(req.len());
    let head_str = String::from_utf8_lossy(&req[..header_end]);
    let first_line = head_str.lines().next().unwrap_or_default();
    let mut parts = first_line.split_whitespace();
    let method = parts.next().unwrap_or_default();
    let target = parts.next().unwrap_or_default();

    let cfg = config.read().map(|g| g.clone()).unwrap_or_default();

    if method.eq_ignore_ascii_case("CONNECT") {
        let (host, port) = match target.rsplit_once(':') {
            Some((h, p)) => (h.trim_matches(['[', ']']), p.parse::<u16>().unwrap_or(443)),
            None => (target.trim_matches(['[', ']']), 443),
        };
        let tunnel = cfg.global_enabled || host_matches_list(host, &cfg.auto_sites);
        if tunnel {
            tunneled_count.fetch_add(1, Ordering::Relaxed);
        }

        // Upstream CustomProxy mode (e.g., Cloudflare WARP 127.0.0.1:40000 or custom HTTP proxy)
        if tunnel && cfg.mode == VpnMode::CustomProxy && !cfg.upstream.trim().is_empty() {
            if let Ok(mut up) = TcpStream::connect(cfg.upstream.trim()) {
                let _ = up.set_nodelay(true);
                let _ = up.write_all(&req);
                let _ = up.flush();
                relay_bidirectional(client, up, false);
                return Ok(());
            }
        }

        let mut remote = match connect_target(host, port, tunnel, doh_cache) {
            Ok(s) => s,
            Err(_) => {
                let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");
                return Ok(());
            }
        };

        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
        client.flush()?;

        // Forward any extra bytes already read after headers
        if header_end < req.len() {
            write_maybe_fragmented(&mut remote, &req[header_end..], tunnel)?;
        }
        relay_bidirectional(client, remote, tunnel);
        return Ok(());
    }

    // Plain HTTP request (GET/POST http://host/path HTTP/1.1)
    let url = match url::Url::parse(target) {
        Ok(u) => u,
        Err(_) => {
            let _ = client.write_all(b"HTTP/1.1 400 Bad Request\r\n\r\n");
            return Ok(());
        }
    };
    let Some(host) = url.host_str() else {
        return Ok(());
    };
    let port = url.port_or_known_default().unwrap_or(80);
    let tunnel = cfg.global_enabled || host_matches_list(host, &cfg.auto_sites);
    if tunnel {
        tunneled_count.fetch_add(1, Ordering::Relaxed);
        if cfg.mode == VpnMode::CustomProxy && !cfg.upstream.trim().is_empty() {
            if let Ok(mut up) = TcpStream::connect(cfg.upstream.trim()) {
                let _ = up.write_all(&req);
                let _ = up.flush();
                relay_bidirectional(client, up, false);
                return Ok(());
            }
        }
    }

    let mut remote = match connect_target(host, port, tunnel, doh_cache) {
        Ok(s) => s,
        Err(_) => {
            let _ = client.write_all(b"HTTP/1.1 502 Bad Gateway\r\n\r\n");
            return Ok(());
        }
    };
    // Rewrite absolute-form request URI to origin-form for direct origin server
    let mut path_q = url.path().to_owned();
    if let Some(q) = url.query() {
        path_q.push('?');
        path_q.push_str(q);
    }
    let version = parts.next().unwrap_or("HTTP/1.1");
    let mut rewritten = format!("{method} {path_q} {version}\r\n");
    for line in head_str.lines().skip(1) {
        if !line.to_ascii_lowercase().starts_with("proxy-connection:") {
            rewritten.push_str(line);
            rewritten.push_str("\r\n");
        }
    }
    rewritten.push_str("\r\n");
    remote.write_all(rewritten.as_bytes())?;
    if header_end < req.len() {
        remote.write_all(&req[header_end..])?;
    }
    remote.flush()?;
    relay_bidirectional(client, remote, false);
    Ok(())
}

/// Splits TLS ClientHello (`0x16 0x03`) into small TCP segments to bypass SNI DPI inspection.
fn write_maybe_fragmented(
    remote: &mut TcpStream,
    data: &[u8],
    fragment_tls: bool,
) -> std::io::Result<()> {
    if fragment_tls && data.len() > 24 && data[0] == 0x16 && data[1] == 0x03 {
        // First split right after record header (2 bytes), then small 16-byte chunks for the first 128 bytes
        let first = 2.min(data.len());
        remote.write_all(&data[..first])?;
        remote.flush()?;
        let mut pos = first;
        let frag_limit = data.len().min(160);
        while pos < frag_limit {
            let next = (pos + 16).min(frag_limit);
            remote.write_all(&data[pos..next])?;
            remote.flush()?;
            pos = next;
        }
        if pos < data.len() {
            remote.write_all(&data[pos..])?;
            remote.flush()?;
        }
        return Ok(());
    }
    remote.write_all(data)?;
    remote.flush()
}

fn relay_bidirectional(mut client: TcpStream, mut remote: TcpStream, fragment_first_tls: bool) {
    let Ok(mut c_read) = client.try_clone() else { return };
    let Ok(mut r_write) = remote.try_clone() else { return };

    let c2r = std::thread::spawn(move || {
        let mut buf = [0u8; 16384];
        let mut first = fragment_first_tls;
        while let Ok(n) = c_read.read(&mut buf) {
            if n == 0 {
                break;
            }
            if write_maybe_fragmented(&mut r_write, &buf[..n], first).is_err() {
                break;
            }
            first = false;
        }
        let _ = r_write.shutdown(std::net::Shutdown::Write);
    });

    let _ = std::io::copy(&mut remote, &mut client);
    let _ = client.shutdown(std::net::Shutdown::Write);
    let _ = c2r.join();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_domains_and_subdomains() {
        let list = vec!["discord.com".to_owned(), "roblox.com".to_owned()];
        assert!(host_matches_list("discord.com", &list));
        assert!(host_matches_list("cdn.discord.com", &list));
        assert!(!host_matches_list("notdiscord.com", &list));
        assert_eq!(normalize_domain("https://www.Discord.com/channels"), Some("discord.com".to_owned()));
        assert_eq!(normalize_domain("*.roblox.com"), Some("roblox.com".to_owned()));
    }
}
