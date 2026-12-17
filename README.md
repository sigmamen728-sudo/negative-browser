<p align="center">
  <img src="assets/negative-logo.webp" alt="NEGATIVE Browser Logo" width="128" />
</p>

<h1 align="center">NEGATIVE Browser v1.3.0</h1>

<p align="center">
  <strong>100% Pure Rust, Lightweight, Liquid Glass Browser for Windows &amp; macOS</strong><br/>
  Built with native Win32/WebView2 &amp; Cocoa/WebKit ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€Â¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã¢â‚¬Â¦Ãƒâ€šÃ‚Â¡ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â zero Electron, zero Node.js runtime, zero bloat.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-v1.3.0-ff6073?style=flat-square" alt="Version v1.3.0" />
  <img src="https://img.shields.io/badge/language-100%25%20Rust-dea584?style=flat-square" alt="100% Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS-0ea5e9?style=flat-square" alt="Windows and macOS" />
  <img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="MIT License" />
</p>

---

## Downloads (v1.3.0)

| Platform | File | Size | SHA-256 |
| --- | --- | --- | --- |
| **Windows (x64 Installer)** | [NEGATIVE-v1.3.0-Setup.exe](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.3.0/NEGATIVE-v1.3.0-Setup.exe) | 2.98 MB | `a0961608efedd5741de2eadc15709f54dc9c17ad282f3a6425582e1712a9f198` |
| **macOS (Apple Silicon)** | [NEGATIVE-v1.3.0-macOS-aarch64.dmg](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.3.0/NEGATIVE-v1.3.0-macOS-aarch64.dmg) | 802 KB | `f95ad8ddd41968752f071ec5c278a050c4ab0215eb0a7f1bc62f7f029c6f7a51` |
| **Source Code (100% Rust)** | [NEGATIVE-v1.3.0-source.zip](https://github.com/sigmamen728-sudo/negative-browser/releases/download/v1.3.0/NEGATIVE-v1.3.0-source.zip) | ~615 KB | [View on Releases](https://github.com/sigmamen728-sudo/negative-browser/releases/tag/v1.3.0) |

> **Upgrading from an older version:** The Windows installer automatically upgrades your existing NEGATIVE installation while preserving all bookmarks, settings, extensions, and browsing data.

---

## Key Features

- **100% Pure Rust Codebase**: Zero standalone HTML, JavaScript, or PowerShell source files. Every UI module, extension CRX3 fetcher, SHA-256 updater is compiled directly into the Rust binary.
- **NEGATIVE Shields**: Built-in ad & tracker blocker with live toolbar & New Tab counters, per-site Shields toggle, Fingerprint Protection, HTTPS upgrade, and 1-click Reader Mode.
- **Authentic Chrome Identity**: Presents a real Google Chrome `User-Agent` and `Sec-CH-UA` Client Hints matching WebView2's underlying Chromium version (no "Download Chrome" nag banners on Google).
- **Liquid Glass Optics**: Real-time refraction, dual-ring specular bevels, 4 presets (`Regular`, `Clear`, `Thick`, `Lens`), and damped-spring tab transitions.
- **Brave/Chrome-Style Downloads**: Native Save-As prompt, live circular progress ring + percentage in the toolbar, and a floating Downloads bubble with speed, ETA, Pause/Resume/Cancel, Open File, and Show in Folder.
- **No-Code Visual Website Editor (Beta)**: Right-click any page ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€Â¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚ÂÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ **DÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€Â¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã‚Â ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬ÃƒÂ¢Ã¢â‚¬ÂÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¼zenle (Beta)** (`Ctrl+Shift+E`) to edit text, colors, images, drag-and-drop ready elements, and local WordPress blocks without modifying the live server.
- **SHA-256 Verified Auto-Updater**: Checks GitHub Releases in the background, verifies installer SHA-256 in pure Rust before execution, and offers 1-click upgrades.

---

## Why Windows SmartScreen / macOS Gatekeeper May Warn You

NEGATIVE is an independent, 100% open-source project and does not yet have a paid EV Windows Code Signing certificate or paid Apple Developer notarization account. Because the binary is unsigned, Windows Defender SmartScreen and macOS Gatekeeper display a standard "unknown publisher" warning.

**How to verify & run safely:**
1. Check the SHA-256 hash above against your downloaded file (`Get-FileHash NEGATIVE-v1.3.0-Setup.exe -Algorithm SHA256` on Windows, or `shasum -a 256 NEGATIVE-v1.3.0-macOS-aarch64.dmg` on macOS).
2. Inspect the full 100% Rust source code in this repository or build it yourself using the commands below.
3. **Windows**: Click **More info ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Â ÃƒÂ¢Ã¢â€šÂ¬Ã¢â€Â¢ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™ÃƒÂ¢Ã¢â€šÂ¬Ã…Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â ÃƒÆ’Ã†â€™Ãƒâ€ Ã¢â‚¬â„¢ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€¦Ã‚Â¡ÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¬ÃƒÆ’Ã†â€™Ãƒâ€šÃ‚Â¢ÃƒÆ’Ã‚Â¢ÃƒÂ¢Ã¢â‚¬Å¡Ã‚Â¬Ãƒâ€šÃ‚ÂÃƒÆ’Ã¢â‚¬Å¡Ãƒâ€šÃ‚Â¢ Run anyway** on the SmartScreen prompt.
4. **macOS**: Drag `NEGATIVE.app` into `/Applications`, then run:
   ```bash
   xattr -cr /Applications/NEGATIVE.app
   ```

---

## Build from Source

### Windows (MSVC)
Requires Rust `1.88+` (`x86_64-pc-windows-msvc` target) and Visual Studio Build Tools (or `xwin` + `rust-lld`):
```powershell
cd windows
cargo build --release --features clean-release
```
The compiled binary is produced at `windows/target/release/negative.exe`. The Win32 icon & version resource source is transparently included in `windows/negative.rc`.

### macOS (Apple Silicon / Intel)
```bash
cd macos
cargo build --release
./build-dmg.sh
```

---

## License

Released under the [MIT License](LICENSE).
