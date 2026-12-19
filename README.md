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

## Downloads (v1.4.0 - all system reales but don t bsd)

| Platform / CPU | File | Status | Size | SHA-256 |
| --- | --- | --- | --- | --- |
| **Windows 10/11 (x64 64-bit Installer)** | [NEGATIVE-v1.4.0-Setup.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-Setup.exe) | Stable | 2.98 MB | `a3cbd95e2236fc25025abdbbf22bcc1f514e3250782e2ba82af65c057f495a0d` |
| **Windows 10/11 (x64 64-bit Portable)** | [NEGATIVE-v1.4.0-windows-x64-portable.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-windows-x64-portable.exe) | Stable | 1.80 MB | `4d840dc0b7170c93ebf7f7df6dc45e7416f4af391eaffc43a3ecdd34b249745f` |
| **Windows 10/11/7 (x86 32-bit Portable)** | [NEGATIVE-v1.4.0-windows-x86-32bit-beta.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-windows-x86-32bit-beta.exe) | Beta (Win7) | 1.66 MB | `2f9e336ed3ea247b24262ee9d9383043876b628b5e6b9db6dcd8e15dbe6632b8` |
| **Windows 10/11 (ARM64 64-bit Portable)** | [NEGATIVE-v1.4.0-windows-arm64.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-windows-arm64.exe) | Stable | 1.71 MB | `63cd01ad2d83cf9a452ad82f2387e138c945324718ad7c7ed90f66933b8d3bdc` |
| **macOS Universal (Apple Silicon + Intel)** | [NEGATIVE-v1.4.0-macOS-universal.dmg](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-macOS-universal.dmg) | Recommended | 3.13 MB | `34f3249464a625f38065c2b0cbf18e6823388cb47426f09ed8882eeafdc79a73` |
| **macOS Apple Silicon (M1/M2/M3/M4)** | [NEGATIVE-v1.4.0-macOS-aarch64.dmg](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-macOS-aarch64.dmg) | Stable | 2.47 MB | `2c60ad476113b26e4e17d8de44bd908cf0b78e717bdf9e2fd668afd4c0209372` |
| **macOS Intel (x86_64 64-bit)** | [NEGATIVE-v1.4.0-macOS-x86_64.dmg](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-macOS-x86_64.dmg) | Stable | 2.51 MB | `b9e32e3d4df905c51eb133946a1e59128cecebc12046bf9ce800f55a92cd1fe3` |
| **Linux (x86_64 64-bit)** | [NEGATIVE-v1.4.0-linux-x86_64-beta.tar.gz](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-linux-x86_64-beta.tar.gz) | Beta (Auto-Deps) | 825 KB | `6a87162ec3e33ca2f9e48408a3cff8fc8b32acfe2fd0f77654a42f084d631f2e` |
| **Linux (ARM64 64-bit)** | [NEGATIVE-v1.4.0-linux-aarch64-beta.tar.gz](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-linux-aarch64-beta.tar.gz) | Beta (Auto-Deps) | 789 KB | `aa269f27d753e520834c4ea4f93fdd7d753d7f3220b0606ec366b3edfcdd0fb0` |
| **Source Code (100% Pure Rust)** | [NEGATIVE-v1.4.0-source.zip](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.4.0/NEGATIVE-v1.4.0-source.zip) | Source | 599 KB | `c6dab18db8988e6cb0652b7b512df3f10bbb588fd15290c4169b92c172e494a5` |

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
