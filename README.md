<p align="center">
  <img src="assets/negative-logo.webp" alt="NEGATIVE Browser Logo" width="128" />
</p>

<h1 align="center">NEGATIVE Browser v1.4.0</h1>

<p align="center">
  <strong>100% Pure Rust, Lightweight, Liquid Glass Browser for Windows, macOS &amp; Linux</strong><br/>
  Built with native Win32/WebView2, Cocoa/WebKit &amp; GTK3/WebKitGTK - zero Electron, zero Node.js runtime, zero bloat.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v1.4.0-ff6073?style=flat-square" alt="Version v1.4.0" />
  <img src="https://img.shields.io/badge/language-100%25%20Rust-dea584?style=flat-square" alt="100% Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-0ea5e9?style=flat-square" alt="Windows, macOS and Linux" />
  <img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="MIT License" />
</p>

---

<p align="center">
  <img src="assets/demo.gif" alt="NEGATIVE Browser demo: welcome screen, browsing and Shields" width="820" />
</p>

<table>
  <tr>
    <td><img src="assets/screenshot-home.png" alt="New tab page" /></td>
    <td><img src="assets/screenshot-shields.png" alt="NEGATIVE Shields popup" /></td>
  </tr>
</table>

---

## Benchmarks (real measurements)

Measured on Windows 11, Intel Core i5-13420H, 15.7 GB RAM, clean profiles, 5 seconds idle on `about:blank` / New Tab. Your numbers will vary.

| | NEGATIVE v1.4.0 | Chrome | Brave | Firefox |
| --- | --- | --- | --- | --- |
| Download (installer / exe) | **2.98 MB** installer, 1.79 MB exe | n/a | n/a | n/a |
| Install folder on disk | **6.2 MB** | 531 MB | 1,677 MB | 372 MB |
| Cold first launch to window | **243 ms** | 869 ms | not measured | not measured |
| Warm launch to window | **126 ms** | not measured | not measured | not measured |
| Idle RAM, whole process tree | 494 MB (7 processes) | 561 MB (8 processes) | not measured | not measured |
| Idle RAM, browser host process | **30 MB** (Rust) | 177 MB | not measured | not measured |

Honest notes:
- NEGATIVE uses the WebView2 (Chromium) runtime already installed with Windows 10/11, so its install size does not include the web engine. Page rendering memory is therefore similar to other Chromium browsers.
- The install folder size for Brave includes every installed version folder. Brave and Firefox launch times could not be captured reliably by the script and are left blank instead of guessed.
---

## Downloads (v1.4.0)

| Platform / CPU | File | Status | Size | SHA-256 |
| --- | --- | --- | --- | --- |
| **Windows 10/11 (x64 64-bit Installer)** | $12.99 MB | `f2bb9f9c5782c41765a1fac199a140786f17cde4da76e61ea47ac93b71bfe8a9` |
| **Windows 10/11 (x64 64-bit Portable)** | $11.83 MB | `f3865d02bc626d6e123a5348c276e6a382b25f880eaa81b498c2bf10088eb601` |
| **Windows 10/11/7 (x86 32-bit Portable)** | $11.70 MB | `e7c9f7ef755ee340d21e1dd56aed7e3f0ee91175da4d52fe8292f6d298bcb89e` |
| **Windows 10/11 (ARM64 64-bit Portable)** | $11.74 MB | `cbde3a9441cc3abf6b57e468f6b5d302aa434cfd363bfbfec5cbb8ecf3a5d1aa` |
| **macOS Universal (Apple Silicon + Intel)** | $12.72 MB | `6814e7884b5c9edeb4fe575964851d45b7ed118dca9b11c44c784559c5896c45` |
| **macOS Apple Silicon (M1/M2/M3/M4)** | $12.10 MB | `e65349e440667be91ea76ddd929318e139151e18f09ba425e41473d41c91491a` |
| **macOS Intel (x86_64 64-bit)** | $12.14 MB | `10b3fb55d89b54f692011c85fed5961eb5f5ae62680e10a3753108f4582e9b18` |
| **Linux (x86_64 64-bit)** | $1832 KB | `e85907978990460e48febefa04c01ea57793723f0af0c2df6c9c1c69d542cff0` |
| **Linux (ARM64 64-bit)** | $1796 KB | `df559d2edeb1261b408bba8750d8261e4ae53043a00d598d5fe84c6ce341b38d` |
| **Source Code (100% Pure Rust)** | $1609 KB | `6564c1b595f0bb059743da1ba2a77d27295d084e23f2f60a61a96a0e20132b4e` |

> **Upgrading from an older version:** The Windows installer automatically upgrades your existing NEGATIVE installation while preserving all bookmarks, settings, extensions, and browsing data.

> **Platform Notes:**
> - **Windows 7 (Beta):** Uses dynamic DPI shims (`GetDpiForWindow` / `SetProcessDpiAwarenessContext` loaded dynamically) to avoid entry-point errors on older Windows. Requires Windows 7 SP1 and Microsoft WebView2 Runtime 109 (experimental, as upstream Rust/WebView2 ended official Windows 7 support).
> - **macOS:** Supports macOS 11.0+ on both **Apple Silicon (M1/M2/M3/M4)** and **Intel (x86_64)**. 32-bit macOS is not supported (removed by Apple in macOS Catalina).
> - **Linux (Beta):** Ships with a static pure-Rust auto-installer launcher (`negative`). On first launch, it automatically detects and installs missing GTK3 / WebKitGTK 4.1 packages (`apt`, `dnf`, `pacman`, `zypper`, `apk`, `xbps`, `emerge`, `eopkg`) using `pkexec` or `sudo`, and applies `WEBKIT_DISABLE_DMABUF_RENDERER=1` for Wayland/NVIDIA stability. Extract the full folder (`negative` + `negative-bin`) and run `./negative`. For 32-bit Linux (`i686`), build from source inside `macos/`.
> - **BSD:** Not included in this release.

---

## Key Features

- **100% Pure Rust Codebase**: Zero standalone HTML, JavaScript, or PowerShell source files. Windows, macOS, and Linux all share the exact same Rust-embedded UI modules.
- **Identical UI Across Windows, macOS & Linux**: Full parity on macOS and Linux with the Windows shell - Liquid Glass optics, all themes, Settings tab, floating popups (Menu, Downloads, Shields, Bookmarks overflow, Tab menu, Statistics), Visual Website Editor, and update checker.
- **Automatic System Dark / Light Theme**: Defaults to `Auto (System)` (`Otomatik (Sistem)`). Automatically follows your OS dark/light mode in real time, including matching native macOS vibrancy materials and crisp dark text in Light mode.
- **NEGATIVE Shields**: Built-in ad and tracker blocker with live toolbar and New Tab counters, per-site Shields toggle, Fingerprint Protection, HTTPS upgrade, and 1-click Reader Mode.
- **Authentic Chrome Identity**: Presents a Google Chrome `User-Agent` and removes residual "Download Chrome" promo banners on Google pages.
- **Floating Downloads Bubble**: Live circular progress ring and percentage in the toolbar, floating Downloads popup with `B / KB / MB / GB / TB / PB` sizing, Open File, and Show in Folder.
- **No-Code Visual Website Editor (Beta)**: Right-click any page -> **Edit (Beta)** (`Ctrl+Shift+E`) to customize text, colors, images, ready elements, and local WordPress blocks without modifying the live server.
- **SHA-256 Verified Auto-Updater**: Checks GitHub Releases in the background, verifies installer SHA-256 in pure Rust before execution on Windows, and notifies you when a new version is available.

---

## First Launch on macOS (Apple Silicon & Intel)

Because NEGATIVE is open-source and not signed with a paid Apple Developer ID certificate, macOS Gatekeeper may show a warning on first launch:

1. Open the `.dmg` and drag **NEGATIVE.app** into **Applications** (do not launch directly from inside the DMG).
2. Open **Terminal** and run (enter your Mac login password when prompted):
   ```bash
   sudo xattr -dr com.apple.quarantine /Applications/NEGATIVE.app && codesign --force --deep --sign - /Applications/NEGATIVE.app && open /Applications/NEGATIVE.app
   ```
3. If macOS still warns, go to **System Settings -> Privacy & Security -> Open Anyway**.

---

## Build from Source

All release binaries are automatically compiled and published via GitHub Actions (`.github/workflows/build.yml`).

### Windows
```powershell
cd windows
cargo build --release --features clean-release
```

### macOS (Apple Silicon, Intel, or Universal)
```bash
cd macos
./build-dmg.sh aarch64-apple-darwin
./build-dmg.sh x86_64-apple-darwin
./build-dmg.sh universal
```

### Linux (Beta)
```bash
cd linux-launcher && cargo build --release
cd ../macos && cargo build --release
../linux-launcher/target/release/negative-linux-launcher --install-deps
```
