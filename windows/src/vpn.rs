//! Pure-Rust Real Remote VPN Relay, Smart Tunnel & Per-Website Auto-VPN Engine.
//!
//! Runs a local HTTP/HTTPS CONNECT proxy on `127.0.0.1:<ephemeral_port>`:
//! - Direct native TCP passthrough for sites that don't need VPN.
//! - When Global VPN is ON **or** the target host matches `auto_sites` (including companion CDN
//!   domains like `rbxcdn.com` for `roblox.com` and `discordapp.net`/`discord.gg` for `discord.com`):
//!   - `RemoteRelay` (default): Routes traffic through verified remote HTTPS CONNECT relay servers
//!     discovered & benchmarked in parallel in pure Rust, with automatic failover.
//!   - `SmartTunnel`: Cloudflare DoH (`1.1.1.1`) + pure-Rust TLS ClientHello fragmentation.
//!   - `CustomProxy`: Routes through a user-configured upstream proxy (e.g. WARP `127.0.0.1:40000`).

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::os::windows::process::CommandExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::HWND;

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const RELAY_CACHE_FILE: &str = "negative-vpn-relays.txt";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VpnMode {
    RemoteRelay,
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
            mode: VpnMode::RemoteRelay,
            upstream: String::new(),
            auto_sites: Vec::new(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct RelayServer {
    pub addr: String,
    pub latency_ms: u32,
}

pub struct VpnEngine {
    pub port: u16,
    hwnd_raw: isize,
    config: Arc<RwLock<VpnConfig>>,
    tunneled_count: Arc<AtomicU64>,
    doh_cache: Arc<RwLock<HashMap<String, (IpAddr, Instant)>>>,
    relays: Arc<RwLock<Vec<RelayServer>>>,
    relay_idx: Arc<AtomicUsize>,
    refreshing: Arc<AtomicBool>,
}

impl VpnEngine {
    pub fn start(hwnd: HWND) -> std::io::Result<Self> {
        let hwnd_raw = hwnd.0 as isize;
        let listener = TcpListener::bind("127.0.0.1:0")?;
        let port = listener.local_addr()?.port();
        let config = Arc::new(RwLock::new(VpnConfig::default()));
        let tunneled_count = Arc::new(AtomicU64::new(0));
        let doh_cache: Arc<RwLock<HashMap<String, (IpAddr, Instant)>>> =
            Arc::new(RwLock::new(HashMap::new()));
        let cached = load_cached_relays();
        let relays: Arc<RwLock<Vec<RelayServer>>> = Arc::new(RwLock::new(cached));
        let relay_idx = Arc::new(AtomicUsize::new(0));
        let refreshing = Arc::new(AtomicBool::new(false));

        // Stream verified remote VPN relays in the background on startup (instant publish on first hit)
        spawn_relay_refresh(hwnd_raw, relays.clone(), relay_idx.clone(), refreshing.clone());

        let cfg_clone = config.clone();
        let cnt_clone = tunneled_count.clone();
        let cache_clone = doh_cache.clone();
        let relays_clone = relays.clone();
        let idx_clone = relay_idx.clone();
        let ref_clone = refreshing.clone();

        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let cfg = cfg_clone.clone();
                let cnt = cnt_clone.clone();
                let cache = cache_clone.clone();
                let rel = relays_clone.clone();
                let idx = idx_clone.clone();
                let refr = ref_clone.clone();
                std::thread::spawn(move || {
                    let _ = handle_client(stream, hwnd_raw, &cfg, &cnt, &cache, &rel, &idx, &refr);
                });
            }
        });

        Ok(Self {
            port,
            hwnd_raw,
            config,
            tunneled_count,
            doh_cache,
            relays,
            relay_idx,
            refreshing,
        })
    }

    pub fn update_config(&self, next: VpnConfig) {
        let needs_relays = next.mode == VpnMode::RemoteRelay
            && (next.global_enabled || !next.auto_sites.is_empty());
        if let Ok(mut guard) = self.config.write() {
            *guard = next;
        }
        if needs_relays && self.relays.read().map(|r| r.is_empty()).unwrap_or(true) {
            spawn_relay_refresh(self.hwnd_raw, self.relays.clone(), self.relay_idx.clone(), self.refreshing.clone());
        }
    }

    pub fn rotate_relay(&self) {
        let len = self.relays.read().map(|r| r.len()).unwrap_or(0);
        if len > 1 {
            self.relay_idx.fetch_add(1, Ordering::Relaxed);
            notify_vpn_ui(self.hwnd_raw);
        } else {
            spawn_relay_refresh(self.hwnd_raw, self.relays.clone(), self.relay_idx.clone(), self.refreshing.clone());
        }
    }

    pub fn refresh_relays(&self) {
        spawn_relay_refresh(self.hwnd_raw, self.relays.clone(), self.relay_idx.clone(), self.refreshing.clone());
    }

    pub fn active_relay_label(&self) -> String {
        if let Ok(list) = self.relays.read() {
            if !list.is_empty() {
                let idx = self.relay_idx.load(Ordering::Relaxed) % list.len();
                let r = &list[idx];
                return format!("{} ({} ms)", r.addr, r.latency_ms);
            }
        }
        if self.refreshing.load(Ordering::Relaxed) {
            "Sunucu aranıyor...".to_owned()
        } else {
            String::new()
        }
    }

    pub fn config(&self) -> VpnConfig {
        self.config.read().map(|g| g.clone()).unwrap_or_default()
    }

    pub fn tunneled_connections(&self) -> u64 {
        self.tunneled_count.load(Ordering::Relaxed)
    }

    pub fn should_tunnel_host(&self, host: &str) -> (bool, bool) {
        let cfg = self.config();
        let auto = host_matches_list(host, &cfg.auto_sites);
        (cfg.global_enabled || auto, auto)
    }
}

fn notify_vpn_ui(hwnd_raw: isize) {
    if hwnd_raw != 0 {
        crate::post(HWND(hwnd_raw as *mut _), crate::Event::VpnUpdated);
    }
}

fn load_cached_relays() -> Vec<RelayServer> {
    let path = std::env::temp_dir().join(RELAY_CACHE_FILE);
    let Ok(raw) = std::fs::read_to_string(path) else { return Vec::new() };
    raw.lines()
        .filter_map(|line| {
            let (addr, ms) = line.split_once('\t')?;
            if addr.parse::<SocketAddr>().is_ok() {
                Some(RelayServer { addr: addr.to_owned(), latency_ms: ms.parse().unwrap_or(150) })
            } else {
                None
            }
        })
        .take(8)
        .collect()
}

fn save_cached_relays(list: &[RelayServer]) {
    let path = std::env::temp_dir().join(RELAY_CACHE_FILE);
    let mut out = String::new();
    for r in list.iter().take(8) {
        use std::fmt::Write as _;
        let _ = writeln!(out, "{}\t{}", r.addr, r.latency_ms);
    }
    let _ = std::fs::write(path, out);
}

fn spawn_relay_refresh(
    hwnd_raw: isize,
    relays: Arc<RwLock<Vec<RelayServer>>>,
    relay_idx: Arc<AtomicUsize>,
    refreshing: Arc<AtomicBool>,
) {
    if refreshing.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(move || {
        let candidates = fetch_relay_candidates();
        let mut handles = Vec::new();
        for addr in candidates.into_iter().take(24) {
            let relays_c = relays.clone();
            let idx_c = relay_idx.clone();
            handles.push(std::thread::spawn(move || {
                if let Some(ms) = probe_connect_relay(&addr) {
                    // Publish IMMEDIATELY the millisecond any fast server responds!
                    if let Ok(mut dst) = relays_c.write() {
                        if let Some(existing) = dst.iter_mut().find(|r| r.addr == addr) {
                            existing.latency_ms = ms;
                        } else {
                            dst.push(RelayServer { addr, latency_ms: ms });
                        }
                        dst.sort_by_key(|r| r.latency_ms);
                        if dst.len() > 12 {
                            dst.truncate(12);
                        }
                        idx_c.store(0, Ordering::Relaxed);
                        save_cached_relays(&dst);
                    }
                    notify_vpn_ui(hwnd_raw);
                }
            }));
        }
        for h in handles {
            let _ = h.join();
        }
        refreshing.store(false, Ordering::SeqCst);
        notify_vpn_ui(hwnd_raw);
    });
}

fn fetch_relay_candidates() -> Vec<String> {
    let urls = [
        "https://api.proxyscrape.com/v2/?request=displayproxies&protocol=http&timeout=2000&country=all&ssl=yes&anonymity=elite",
        "https://api.proxyscrape.com/v2/?request=displayproxies&protocol=http&timeout=2500&country=all&ssl=yes&anonymity=anonymous",
    ];
    let mut out = Vec::new();
    for url in urls {
        if let Ok(o) = Command::new("curl.exe")
            .args(["-fsSL", "--max-time", "4", url])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            if o.status.success() {
                let body = String::from_utf8_lossy(&o.stdout);
                for line in body.lines() {
                    let s = line.trim();
                    if s.parse::<SocketAddr>().is_ok() && !out.iter().any(|x| x == s) {
                        out.push(s.to_owned());
                    }
                }
            }
        }
        if out.len() >= 16 {
            break;
        }
    }
    out
}

/// Fast probe (<1.5s): tests if a remote HTTP proxy establishes a working HTTPS CONNECT tunnel.
fn probe_connect_relay(addr_str: &str) -> Option<u32> {
    let sock: SocketAddr = addr_str.parse().ok()?;
    let start = Instant::now();
    let mut stream = TcpStream::connect_timeout(&sock, Duration::from_millis(1200)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));
    let probe = b"CONNECT www.roblox.com:443 HTTP/1.1\r\nHost: www.roblox.com:443\r\nProxy-Connection: keep-alive\r\n\r\n";
    stream.write_all(probe).ok()?;
    stream.flush().ok()?;
    let mut buf = [0u8; 256];
    let n = stream.read(&mut buf).ok()?;
    let resp = String::from_utf8_lossy(&buf[..n]);
    if resp.starts_with("HTTP/1.1 200") || resp.starts_with("HTTP/1.0 200") {
        Some(start.elapsed().as_millis().min(u32::MAX as u128) as u32)
    } else {
        None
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

fn domain_covers(host: &str, rule: &str) -> bool {
    host == rule
        || host
            .strip_suffix(rule)
            .is_some_and(|prefix| prefix.ends_with('.'))
}

pub fn host_matches_list(host: &str, list: &[String]) -> bool {
    let h = host.trim().to_ascii_lowercase();
    let h = h.trim_end_matches('.');
    if h.is_empty() {
        return false;
    }
    for rule in list {
        if domain_covers(h, rule) {
            return true;
        }
        // Automatically include companion CDN/API domains for popular blocked sites
        if rule == "roblox.com" && (domain_covers(h, "rbxcdn.com") || domain_covers(h, "robloxlabs.com")) {
            return true;
        }
        if rule == "discord.com"
            && (domain_covers(h, "discordapp.com")
                || domain_covers(h, "discordapp.net")
                || domain_covers(h, "discord.gg")
                || domain_covers(h, "discord.media"))
        {
            return true;
        }
    }
    false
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
    let url = format!("https://1.1.1.1/dns-query?name={host}&type=A");
    let out = Command::new("curl.exe")
        .args(["-fsSL", "--max-time", "5", "-H", "accept: application/dns-json", &url])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let body = String::from_utf8_lossy(&out.stdout);
    let answer_pos = body.find("\"Answer\"")?;
    let mut rest = &body[answer_pos..];
    while let Some(pos) = rest.find("\"data\"") {
        rest = &rest[pos + 6..];
        let after = rest.trim_start().strip_prefix(':')?.trim_start();
        if let Some(s) = after.strip_prefix('"') {
            if let Some(end) = s.find('"') {
                if let Ok(ip) = s[..end].parse::<IpAddr>() {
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

fn connect_via_remote_relays(
    req: &[u8],
    hwnd_raw: isize,
    relays: &Arc<RwLock<Vec<RelayServer>>>,
    relay_idx: &Arc<AtomicUsize>,
    refreshing: &Arc<AtomicBool>,
) -> Option<TcpStream> {
    let snapshot: Vec<RelayServer> = relays.read().ok()?.clone();
    if snapshot.is_empty() {
        spawn_relay_refresh(hwnd_raw, relays.clone(), relay_idx.clone(), refreshing.clone());
        return None;
    }
    let start_i = relay_idx.load(Ordering::Relaxed) % snapshot.len();
    for attempt in 0..snapshot.len().min(4) {
        let idx = (start_i + attempt) % snapshot.len();
        if let Ok(sock) = snapshot[idx].addr.parse::<SocketAddr>() {
            if let Ok(mut up) = TcpStream::connect_timeout(&sock, Duration::from_millis(2500)) {
                let _ = up.set_nodelay(true);
                if up.write_all(req).is_ok() && up.flush().is_ok() {
                    if attempt > 0 {
                        relay_idx.store(idx, Ordering::Relaxed);
                        notify_vpn_ui(hwnd_raw);
                    }
                    return Some(up);
                }
            }
        }
    }
    spawn_relay_refresh(hwnd_raw, relays.clone(), relay_idx.clone(), refreshing.clone());
    None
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
    hwnd_raw: isize,
    config: &Arc<RwLock<VpnConfig>>,
    tunneled_count: &Arc<AtomicU64>,
    doh_cache: &Arc<RwLock<HashMap<String, (IpAddr, Instant)>>>,
    relays: &Arc<RwLock<Vec<RelayServer>>>,
    relay_idx: &Arc<AtomicUsize>,
    refreshing: &Arc<AtomicBool>,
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

            // Mode 1: Real Remote VPN Relay (auto-discovered & verified!)
            if cfg.mode == VpnMode::RemoteRelay {
                if let Some(up) = connect_via_remote_relays(&req, hwnd_raw, relays, relay_idx, refreshing) {
                    relay_bidirectional(client, up, false);
                    return Ok(());
                }
            }

            // Mode 2: Custom Upstream Proxy / WARP
            if cfg.mode == VpnMode::CustomProxy && !cfg.upstream.trim().is_empty() {
                if let Ok(mut up) = TcpStream::connect(cfg.upstream.trim()) {
                    let _ = up.set_nodelay(true);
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

        client.write_all(b"HTTP/1.1 200 Connection Established\r\n\r\n")?;
        client.flush()?;

        if header_end < req.len() {
            write_maybe_fragmented(&mut remote, &req[header_end..], tunnel)?;
        }
        relay_bidirectional(client, remote, tunnel);
        return Ok(());
    }

    // Plain HTTP request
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
        if cfg.mode == VpnMode::RemoteRelay {
            if let Some(up) = connect_via_remote_relays(&req, hwnd_raw, relays, relay_idx, refreshing) {
                relay_bidirectional(client, up, false);
                return Ok(());
            }
        }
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

fn write_maybe_fragmented(
    remote: &mut TcpStream,
    data: &[u8],
    fragment_tls: bool,
) -> std::io::Result<()> {
    if fragment_tls && data.len() > 24 && data[0] == 0x16 && data[1] == 0x03 {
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
        assert!(host_matches_list("cdn.discordapp.com", &list));
        assert!(host_matches_list("tr.rbxcdn.com", &list));
        assert!(!host_matches_list("notdiscord.com", &list));
        assert_eq!(normalize_domain("https://www.Discord.com/channels"), Some("discord.com".to_owned()));
        assert_eq!(normalize_domain("*.roblox.com"), Some("roblox.com".to_owned()));
    }
}
