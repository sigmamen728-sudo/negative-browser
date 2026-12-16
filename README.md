<p align="center">
  <img src="assets/negative-logo.webp" alt="NEGATIVE Browser Logo" width="112" height="112" />
</p>

<h1 align="center">NEGATIVE Browser v1</h1>

<p align="center">
  <strong>A fast, lightweight, open-source web browser built in pure Rust for Windows and macOS.</strong>
</p>

<p align="center">
  <a href="https://github.com/sigmamen728-sudo/negative-browser/releases/tag/v1.2.0"><img src="https://img.shields.io/badge/release-v1%20Bug%20Fixes%20(1.0.1)-ff5f7e?style=flat-square" alt="Release v1.2.0" /></a>
  <img src="https://img.shields.io/badge/language-Rust-f95d2b?style=flat-square" alt="Rust" />
  <img src="https://img.shields.io/badge/platform-Windows%20x64%20%7C%20macOS%20Apple%20Silicon-3b82f6?style=flat-square" alt="Platforms" />
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-10b981?style=flat-square" alt="MIT License" /></a>
</p>

---

## Overview

**NEGATIVE** is an independent, open-source desktop browser written in **Rust** (compiled with `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`, and static CRT on Windows). It pairs native OS web engines (**WebView2 / Chromium** on Windows, **WKWebView** on macOS) with a tiny native shell (`1.72 MB` on Windows, `802 KB` DMG on macOS), real **Windows 11 DWM Acrylic/Mica + GPU Liquid Glass optics**, a built-in **No-Code Visual Website Editor**, automatic **GitHub Release update notifications**, and strict local privacy.

All official releases are packaged completely **clean** Ã¢â‚¬â€ zero preloaded personal data, zero accounts, zero tracking, and zero telemetry.

---

## Key Features

- **Pure-Rust Native Shell (`1.72 MB` Windows / `802 KB` macOS DMG):** Instant startup, low memory footprint, and zero Electron/Node overhead.
- **GPU Liquid Glass Optics & Analytical Spring Physics:** Continuous-curvature Apple superellipse (`sd_squircle`) corners, dual-ring bevel + liquid-droplet pinch refraction, far-side chromatic dispersion, caustic tinted drop shadows, touch-point radial press glow, 4 material presets (`Regular`, `Clear`, `Thick`, `Lens`), and analytical damped-spring active-tab morphing (`0%` idle CPU) paired with native Windows 11 DWM Acrylic / Mica / Mica Alt.
- **13 Built-In Themes & Custom Controls:** Classic, Liquid Glass, Fluent, OLED Black, Deep Tide, Glacier, Solarized, Catppuccin Mocha/Latte, Nord, Dracula, Tokyo City, and Gruvbox Ã¢â‚¬â€ with adjustable glass opacity (`0Ã¢â‚¬â€œ75%`), border glow, and universal corner roundness (`0Ã¢â‚¬â€œ24 px`).
- **No-Code Visual Website Editor (`DÃƒÂ¼zenle (Beta)`):** Right-click any webpage (or press `Ctrl+Shift+E`) to open side-by-side panels that shrink the page cleanly without overlapping it. Drag-and-drop ready elements & WordPress Gutenberg blocks, edit text/images/colors without code, search & locally inject frontend assets from **WordPress.org**, and save changes **strictly locally in your own browser** (never modifies remote servers).
- **Automatic GitHub Update Checker & 1-Click Upgrade:** Asynchronously checks GitHub Releases in the background and offers a 1-click upgrade that preserves 100% of your bookmarks, passwords, extensions, and settings.
- **Clean Chrome-Style UX:** Dedicated `negative://settings` tab (`Ctrl+,`), compact essential three-dots menu, borderless macOS-style window controls, and a favicon bookmarks bar with overflow menu.
- **Memory & Speed Controls:** 4 tab sleep modes (`Lowest RAM` from 30s, `Balanced`, `Fastest`, `Most tabs`), configurable RAM threshold (`512 MiB` Ã¢â‚¬â€œ `3 GiB`), built-in ad & tracker blocker, and Chromium GPU/Zero-Copy/Parallel Downloading flags.
- **Pure-Rust Browser Data Importer:** Import bookmarks (up to 2,000), history (pure-Rust SQLite 3 B-tree reader), extensions, and CSV passwords from Chrome, Edge, Brave, Opera, Opera GX, Vivaldi, and Firefox.
- **First-Launch Experience:** Pixel-art Rust crab rising from the sea on first launch, followed by a clean onboarding wizard.
- **Built-In Local Site Hosting & 7 Languages:** Host local static folders directly from the browser; full UI support for `EN, TR, RU, DE, FR, ES, IT`.

---

## Download & Installation

Download the latest clean **v1 Bug Fixes (`v1.2.0`)** release from the [**GitHub Releases page**](https://github.com/sigmamen728-sudo/negative-browser/releases/tag/v1.2.0):

| Platform | File | Size |
|---|---|---|
| **Windows (x64 Installer)** | `NEGATIVE-v1.2.0-Setup.exe` | `2.97 MB` |
| **macOS (Apple Silicon `arm64`)** | `NEGATIVE-v1-macOS-aarch64.dmg` | `802 KB` |
| **Full Open-Source Archive** | `NEGATIVE-v1-BugFixes-source.zip` | `576 KB` |

### Windows
1. Download and run **`NEGATIVE-v1.2.0-Setup.exe`**.
2. If you already have an older version of NEGATIVE installed, the installer automatically closes it, removes the old binaries, and preserves all of your existing bookmarks, passwords, extensions, and settings.
3. Fresh installs start completely clean with zero personal data.

### macOS (Apple Silicon)
1. Download and open **`NEGATIVE-v1-macOS-aarch64.dmg`**.
2. Drag **`NEGATIVE.app`** into your **`Applications`** folder.

---

## Security & Trust: Why Windows or macOS May Show a Warning

When you download NEGATIVE, **Windows Defender SmartScreen** (*"Windows protected your PC"*) or **macOS Gatekeeper** (*"Apple could not verify NEGATIVE.app is free of malware"*) may show a security warning.

### Why does this happen?
This warning does **NOT** mean NEGATIVE contains a virus or malware. Both Microsoft and Apple display this warning by default for **every** newly compiled open-source application that is not signed with a paid commercial certificate:
- **macOS** requires a paid **Apple Developer Program (\$99/year)** membership to notarize `.app` / `.dmg` bundles.
- **Windows** requires a paid **EV / Authenticode Code Signing certificate** (or Microsoft Trusted Signing) to bypass SmartScreen's "Unrecognized App" filter.

Because NEGATIVE is a free, independent open-source project without paid commercial signing certificates, the operating system simply cannot verify the publisher automatically.

### How to Open NEGATIVE Safely

#### On Windows (SmartScreen)
1. Double-click `NEGATIVE-v1.2.0-Setup.exe`.
2. When the blue **"Windows protected your PC"** dialog appears, click **"More info"**.
3. Click **"Run anyway"** to start the installer.

#### On macOS (Gatekeeper)
1. Drag `NEGATIVE.app` into `/Applications`.
2. **Option A (System Settings):** Try opening `NEGATIVE.app`, click **Done**, then open **System Settings Ã¢â€ â€™ Privacy & Security**, scroll to the bottom, and click **Open Anyway** next to `NEGATIVE.app`.
3. **Option B (Terminal Ã¢â‚¬â€ single command):**
   ```bash
   xattr -cr /Applications/NEGATIVE.app
   ```
   Then open `NEGATIVE.app` normally from Applications.

### How to Verify & Prove NEGATIVE Is 100% Safe

You never have to take our word for it Ã¢â‚¬â€ you can independently verify everything:

1. **100% Open Source & Auditable:** Every single line of Rust code that compiles into `NEGATIVE.exe` and `NEGATIVE.app` is published right here in [`windows/src/`](windows/src/) and [`macos/src/`](macos/src/). There is no obfuscated code, no hidden background service, no telemetry, and no closed-source binary blob.
2. **Build It Yourself From Source:** You can inspect the code and compile the exact executable on your own machine (see **Build from Source** below).
3. **Independent Antivirus Scan:** Upload any release file (or its SHA-256 hash below) to [**VirusTotal**](https://www.virustotal.com/) to inspect multi-engine scan results.
4. **Verify File Integrity (SHA-256 Checksums):**

```text
766a410260a48e47a3fff6787ccc9e9bca46845564c9ea4516a1f9b2170f5d22  NEGATIVE-v1.2.0-Setup.exe
766a410260a48e47a3fff6787ccc9e9bca46845564c9ea4516a1f9b2170f5d22  NEGATIVE-v1-macOS-aarch64.dmg
```
*(The `NEGATIVE-v1-BugFixes-source.zip` SHA-256 checksum is published directly in the [v1 Bug Fixes Release Notes](https://github.com/sigmamen728-sudo/negative-browser/releases/tag/v1.2.0).)*

**Verify on Windows (PowerShell):**
```powershell
Get-FileHash .\NEGATIVE-v1.2.0-Setup.exe -Algorithm SHA256
```

**Verify on macOS (Terminal):**
```bash
shasum -a 256 NEGATIVE-v1-macOS-aarch64.dmg
```

---

## Build from Source

### Windows (x64)
Requires **Rust 1.88+** (`x86_64-pc-windows-msvc` target) and Visual Studio Build Tools (or `xwin` + `rust-lld`):
```powershell
cd windows
cargo build --target x86_64-pc-windows-msvc --release --features clean-release
```
The compiled executable will be created at:
`windows/target/x86_64-pc-windows-msvc/release/negative.exe`

### macOS (Apple Silicon `arm64`)
Requires **Rust 1.88+** and Xcode Command Line Tools:
```bash
cd macos
cargo build --release --target aarch64-apple-darwin
```

---

## License

NEGATIVE Browser is open-source software licensed under the [**MIT License**](LICENSE).
