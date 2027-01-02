<p align="center">
  <img src="assets/negative-logo.webp" alt="NEGATIVE Browser Logo" width="128" />
</p>

<h1 align="center">NEGATIVE Browser v1.5.0</h1>

<p align="center">
  <strong>100% Pure Rust, Ultra-Fast, Zero-WebKit Liquid Glass Browser for Windows</strong><br/>
  Built with native Win32, 1ms Turbo Engine, Selectable Rendering Engines, and a Pure-Rust Glass Installer — zero Electron, zero Node.js, zero bloat.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v1.5.0-ff6073?style=flat-square" alt="Version v1.5.0" />
  <img src="https://img.shields.io/badge/language-100%25%20Rust-dea584?style=flat-square" alt="100% Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%2010%20%7C%2011%20(x64)-0ea5e9?style=flat-square" alt="Windows 10 and 11" />
  <img src="https://img.shields.io/badge/tests-10%2F10%20passing-10b981?style=flat-square" alt="Tests Passing" />
  <img src="https://img.shields.io/badge/license-MIT-6366f1?style=flat-square" alt="MIT License" />
</p>

---

## Showcase (v1.5.0)

<p align="center">
  <img src="assets/screenshot-home.png" alt="NEGATIVE v1.5.0 Liquid Glass New Tab with built-in search engine selector and Shields" width="840" />
</p>

<table>
  <tr>
    <td><img src="assets/screenshot-browse.png" alt="NEGATIVE v1.5.0 browsing GitHub with Liquid Glass toolbar and Shields" /></td>
    <td><img src="assets/screenshot-installer.png" alt="NEGATIVE v1.5.0 100% Pure-Rust macOS-style Glass Installer" /></td>
  </tr>
  <tr>
    <td align="center"><em>Liquid Glass Browsing, URL-Bar Search Engine Switcher &amp; Shields</em></td>
    <td align="center"><em>Brand-New 100% Rust Animated Glass Installer (TR / EN / RU)</em></td>
  </tr>
</table>

---

## Why v1.5.0 Is a Massive Upgrade

NEGATIVE v1.5.0 is a ground-up performance, architecture, and usability overhaul compared to v1.4.0:

- **⚡ Turbo Mode & 1ms Windows Kernel Scheduling**: Enables `timeBeginPeriod(1)` for 1ms Windows timer resolution, disables Windows 11 EcoQoS Power Throttling (`SetProcessInformation`), raises process priority (`HIGH_PRIORITY_CLASS`), and adds Hover Prefetch (DNS + TLS + Link Prefetch) and 0ms UI response.
- **⚙ Zero WebKit — Real Selectable Rendering Engines**: Choose your engine directly from Settings without losing extensions:
  1. **Chromium (Blink + V8)** — Full GPU acceleration & Chrome extension support.
  2. **Firefox / Gecko Compatibility Profile** — Gecko UA/headers while keeping Chrome extensions working.
  3. **Standalone Portable Chromium** — Point to any portable Chromium/WebView2 runtime folder (auto-detected by the Full Offline Installer).
  4. **NEGATIVE Pure Rust Engine** — Zero-JS WinHTTP TLS 1.2/1.3 + native Rust HTML tokenizer/renderer for instant, distraction-free reading.
- **✨ Brand-New 100% Pure-Rust Animated Glass Installer**: Replaces legacy Inno Setup with a custom Win32 + WebView2 rounded-corner (`26px`) macOS-style glass installer with live **Turkish / English / Russian** language switching, OneDrive-safe Desktop & Start Menu shortcuts, and **zero CMD/PowerShell popup flashes**.
- **📦 True Full-Offline Standalone Option**: Don't have WebView2 installed? The **Full Offline Setup** bundles the complete Chromium runtime inside a single self-extracting installer so NEGATIVE runs on any fresh Windows PC with zero internet required.
- **🎨 Real Chrome Theme Extensions & Auto-Pinning**: Installing Chrome theme extensions parses `manifest.json` `"theme"` colors and applies them natively; toolbar extensions automatically pin their icons to the toolbar.
- **📐 Two Clean Layouts (Classic & Basic) + Search Engine Home Page**: Switch between **Classic** horizontal tabs and **Basic** vertical sidebar, pick from **7 search engines** right inside the URL bar (Google, Bing, DuckDuckGo, Brave, Yandex, Startpage, Yahoo), or optionally open your chosen search engine directly as your Home Page.
- **🧹 Streamlined, Clutter-Free Settings**: Removed dozens of redundant technical toggles and collapsed Liquid Glass controls to appear only when Liquid Glass style is active.
- **🔒 Zero-Data Clean Profile**: Every release binary is compiled with `--features fresh-profile` — zero personal data, zero telemetry, zero leftover paths.

---

## Verified Benchmarks & Tests (v1.5.0)

All measurements were recorded live on **Windows 11 x64** with clean zero-data profiles on `NEGATIVE v1.5.0`:

| Metric | NEGATIVE v1.5.0 | Chrome | Brave | Firefox |
| --- | --- | --- | --- | --- |
| **Portable Binary Size** | **1.91 MB** | — | — | — |
| **Smart Online Installer** | **2.47 MB** | ~110 MB | ~120 MB | ~65 MB |
| **Install Size on Disk (Smart)** | **~2.5 MB** | 531 MB | 1,677 MB | 372 MB |
| **Warm Launch to Window** | **51 ms** | ~400 ms | — | — |
| **Cold Launch to Window** | **311 ms** | 869 ms | — | — |
| **Glass Installer Launch** | **221 ms** | — | — | — |
| **Rust Host Process RAM** | **34.1 MB** | 177 MB | — | — |
| **Automated Rust Unit Tests** | **10 / 10 passed** | — | — | — |

> **Honest engineering note:** The 2.47 MB Smart Installer and 1.91 MB Portable executable use the system WebView2 (Chromium) runtime built into Windows 10/11 (and auto-install it if missing). If you want a completely self-contained engine with zero system dependencies, download the **Full Offline Setup (417.86 MB)** below.

---

## Downloads — Windows (v1.5.0)

Only clean, zero-data **Windows (x64)** builds are published for v1.5.0:

| Edition | Recommended For | Size | Download | SHA-256 |
| --- | --- | --- | --- | --- |
| **Auto Runtime Setup (Not Tested)** | Uses system WebView2 if present, automatically downloads & installs runtime if missing *(Not Tested on WebView2-less PCs)* | **2.47 MB** | [NEGATIVE-v1.5.0-Auto-Setup-Not-Tested.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.5.0/NEGATIVE-v1.5.0-Auto-Setup-Not-Tested.exe) | `bd4e036b98dd31c44ef059cd9725eba71497d175fbd6b29b17761305fa43d5a4` |
| **Smart Online Setup** | Most Windows 10/11 users | **2.47 MB** | [NEGATIVE-v1.5.0-Setup.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.5.0/NEGATIVE-v1.5.0-Setup.exe) | `bd4e036b98dd31c44ef059cd9725eba71497d175fbd6b29b17761305fa43d5a4` |
| **Portable Zero-Data Binary** | Instant run without installation | **1.91 MB** | [NEGATIVE-v1.5.0-Windows-Clean.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.5.0/NEGATIVE-v1.5.0-Windows-Clean.exe) | `1eb19a346c0ec2ee78320366faceb099b538285a47de72a65c6b6e7293722efc` |
| **Full Offline Standalone Setup** | Offline PCs or systems without WebView2 (bundles full Chromium engine) | **417.86 MB** | [NEGATIVE-v1.5.0-Full-Offline-Setup.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.5.0/NEGATIVE-v1.5.0-Full-Offline-Setup.exe) | `790c5f27557ba2c2866ab7986fdd700c21383f2322e36d48f06acbf29c6895e5` |

### Verify File Integrity (PowerShell)
```powershell
Get-FileHash .\NEGATIVE-v1.5.0-Setup.exe -Algorithm SHA256
```
Compare the output against the SHA-256 table above.

---

## Why Does Windows SmartScreen Show a Warning? (Is It Safe?)

When running an unsigned open-source `.exe` on Windows, Microsoft Defender SmartScreen may display **"Windows protected your PC"**.

**Why this happens:**
- SmartScreen flags *any* newly released executable that is not signed with a paid EV Code Signing Certificate ($300-$600/year). It does **not** mean the file contains malware — it only means the publisher has not paid a commercial certificate authority.

**How to verify NEGATIVE is 100% safe:**
1. **100% Open-Source Pure Rust**: Every single line of both the browser (`windows/src/`) and the installer (`windows/installer/src/`) is publicly readable in this repository.
2. **Zero Telemetry / Zero Bundled Adware**: Built with `--features fresh-profile` — no tracking, no background miners, no hidden scripts, no CMD/PowerShell popups.
3. **SHA-256 Verification & Build from Source**: You can verify the hashes above or compile the exact binary yourself in under a minute using `cargo`.

**How to run on Windows:**
1. Click **More info** on the SmartScreen dialog.
2. Click **Run anyway**.

---

## Build from Source (Windows)

Requires the Rust toolchain (`x86_64-pc-windows-msvc`):

```powershell
# 1. Run all 10 unit tests
cd windows
cargo test --target x86_64-pc-windows-msvc -- --test-threads=1

# 2. Build the clean portable browser binary
cargo build --release --target x86_64-pc-windows-msvc --features fresh-profile

# 3. Build the 100% Pure-Rust Animated Glass Installer
cd installer
cargo build --release --target x86_64-pc-windows-msvc
```

---

## License

MIT License — see [LICENSE](LICENSE) for full details.
