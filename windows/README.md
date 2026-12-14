# NEGATIVE

NEGATIVE is a Windows browser focused on fast startup, low idle overhead, and responsive tab switching. The Rust application paints its native Win32 interface before creating any WebView2 environment. Empty tabs cost no renderer, and open pages share one WebView2 environment and browser profile.

## Run and build

The x64 release requires Windows 10 or 11 and the [Evergreen WebView2 Runtime](https://developer.microsoft.com/en-us/microsoft-edge/webview2/). Run `negative.exe` from the release folder. Regular browsing data is stored under `%LOCALAPPDATA%\NEGATIVE\WebView2`.

For a source build, install Rust 1.88 or later and the Windows SDK and MSVC C++ build tools, then run this from the project directory:

```powershell
cargo test --locked
cargo build --release --locked
.\target\release\negative.exe
```

Use the x64 MSVC target for the single-EXE package. The build statically links the C runtime and WebView2 loader. The Evergreen WebView2 rendering runtime is supplied by Windows. The release profile uses thin LTO, one codegen unit, symbol stripping, and abort-on-panic.

Use an explicit HTTP URL for an HTTP-only local server. Bare hostnames default to HTTPS, and text searches use DuckDuckGo. `--profile <directory>` selects a separate WebView2 data folder for testing, and a positional URL opens on launch.

| Shortcut | Action |
|---|---|
| Ctrl+L or F6 | Focus the address bar |
| Ctrl+T / Ctrl+W | Open / close the current tab |
| Ctrl+Tab / Ctrl+Shift+Tab | Switch to the next / previous tab |
| Alt+Left / Alt+Right | Go back / forward |
| F5 or Ctrl+R | Reload |
| Esc | Stop loading |

Click **Sleep: Off** to cycle through Balanced, Aggressive, and Off. Use **Keep awake** on tabs that must keep running in the background. **RAM trigger** selects a soft threshold that brings eligible tabs forward in the suspension schedule. These controls apply to the running session.

## Performance and security

- [Speed engine and benchmark design](PERFORMANCE.md)
- [Security and compatibility boundaries](SECURITY.md)
