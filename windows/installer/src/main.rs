#![windows_subsystem = "windows"]

use std::{
    cell::RefCell,
    ffi::c_void,
    fs::{self, File},
    io::{Read, Seek, SeekFrom, Write},
    os::windows::{ffi::OsStrExt, process::CommandExt},
    path::{Path, PathBuf},
    process::Command,
    thread,
};
use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
    core::{w, Error, Interface, PCWSTR, PWSTR, Result},
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Gdi::{CreateRoundRectRgn, GetStockObject, SetWindowRgn, HBRUSH, BLACK_BRUSH, UpdateWindow},
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED},
            LibraryLoader::GetModuleHandleW,
            Registry::{RegCreateKeyExW, RegOpenKeyExW, RegSetValueExW, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ},
        },
        UI::{
            HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2},
            Shell::{
                FOLDERID_Desktop, FOLDERID_Programs, FileOpenDialog, IFileOpenDialog, IShellLinkW,
                SHGetKnownFolderPath, ShellLink, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS,
                KF_FLAG_DEFAULT, SIGDN_FILESYSPATH,
            },
            WindowsAndMessaging::*,
        },
    },
};

const PAYLOAD: &[u8] = include_bytes!("../../target/x86_64-pc-windows-msvc/release/negative.exe");
const SFX_MAGIC: &[u8; 8] = b"NEGOFFLN";
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const MSG_INSTALL_PROGRESS: u32 = WM_APP + 10;
const MSG_INSTALL_DONE: u32 = WM_APP + 11;
const MSG_INSTALL_ERR: u32 = WM_APP + 12;
const MSG_DIR_PICKED: u32 = WM_APP + 13;

#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(hwnd: HWND, attr: u32, value: *const i32, size: u32) -> i32;
}

thread_local! {
    static CTRL: RefCell<Option<ICoreWebView2Controller>> = const { RefCell::new(None) };
    static INSTALL_PATH: RefCell<PathBuf> = RefCell::new(default_install_dir());
    static LAUNCH_AFTER: RefCell<bool> = const { RefCell::new(true) };
    static LAST_ERR: RefCell<String> = const { RefCell::new(String::new()) };
    static PICKED_DIR: RefCell<String> = const { RefCell::new(String::new()) };
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Checks whether this installer executable has an appended offline Chromium ZIP payload (SFX).
fn detect_sfx_payload() -> Option<(PathBuf, u64, u64)> {
    let exe = std::env::current_exe().ok()?;
    let mut f = File::open(&exe).ok()?;
    let len = f.metadata().ok()?.len();
    if len < 16 {
        return None;
    }
    f.seek(SeekFrom::End(-16)).ok()?;
    let mut tail = [0u8; 16];
    f.read_exact(&mut tail).ok()?;
    if &tail[8..16] != SFX_MAGIC {
        return None;
    }
    let offset = u64::from_le_bytes(tail[0..8].try_into().ok()?);
    let zip_len = len.checked_sub(16)?.checked_sub(offset)?;
    if zip_len < 1024 {
        return None;
    }
    Some((exe, offset, zip_len))
}

fn extract_sfx_runtime(exe: &Path, offset: u64, zip_len: u64, dest_dir: &Path) -> std::result::Result<(), String> {
    let tmp_zip = std::env::temp_dir().join(format!("neg-offline-{}.zip", std::process::id()));
    {
        let mut src = File::open(exe).map_err(|e| format!("Paket okunamadı: {e}"))?;
        src.seek(SeekFrom::Start(offset)).map_err(|e| format!("Konum hatası: {e}"))?;
        let mut dst = File::create(&tmp_zip).map_err(|e| format!("Geçici arşiv oluşturulamadı: {e}"))?;
        let mut remaining = zip_len;
        let mut buf = vec![0u8; 256 * 1024];
        while remaining > 0 {
            let to_read = (buf.len() as u64).min(remaining) as usize;
            let n = src.read(&mut buf[..to_read]).map_err(|e| format!("Okuma hatası: {e}"))?;
            if n == 0 { break; }
            dst.write_all(&buf[..n]).map_err(|e| format!("Yazma hatası: {e}"))?;
            remaining -= n as u64;
        }
    }
    let _ = fs::create_dir_all(dest_dir);
    let zip_s = tmp_zip.to_string_lossy().replace('\'', "''");
    let dst_s = dest_dir.to_string_lossy().replace('\'', "''");
    let ok = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!("Add-Type -AssemblyName System.IO.Compression.FileSystem; [System.IO.Compression.ZipFile]::ExtractToDirectory('{zip_s}', '{dst_s}', $true)"),
        ])
        .status()
        .is_ok_and(|s| s.success());
    let _ = fs::remove_file(&tmp_zip);
    if !ok {
        // Fallback for older .NET without 3-arg ExtractToDirectory overload
        let _ = fs::remove_dir_all(dest_dir);
        let _ = fs::create_dir_all(dest_dir);
        let mut src = File::open(exe).map_err(|e| format!("Paket okunamadı: {e}"))?;
        src.seek(SeekFrom::Start(offset)).map_err(|e| format!("Konum hatası: {e}"))?;
        let mut dst = File::create(&tmp_zip).map_err(|e| format!("Geçici arşiv oluşturulamadı: {e}"))?;
        let mut remaining = zip_len;
        let mut buf = vec![0u8; 256 * 1024];
        while remaining > 0 {
            let to_read = (buf.len() as u64).min(remaining) as usize;
            let n = src.read(&mut buf[..to_read]).map_err(|e| format!("Okuma hatası: {e}"))?;
            if n == 0 { break; }
            dst.write_all(&buf[..n]).map_err(|e| format!("Yazma hatası: {e}"))?;
            remaining -= n as u64;
        }
        drop(dst);
        let ok2 = Command::new("powershell")
            .creation_flags(CREATE_NO_WINDOW)
            .args([
                "-NoProfile",
                "-WindowStyle",
                "Hidden",
                "-Command",
                &format!("Expand-Archive -LiteralPath '{zip_s}' -DestinationPath '{dst_s}' -Force"),
            ])
            .status()
            .is_ok_and(|s| s.success());
        let _ = fs::remove_file(&tmp_zip);
        if !ok2 {
            return Err("Bağımsız Chromium motoru çıkarılamadı".into());
        }
    }
    Ok(())
}

fn known_folder(id: &windows::core::GUID) -> Option<PathBuf> {
    unsafe {
        let p = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let s = p.to_string().ok();
        CoTaskMemFree(Some(p.0 as *const c_void));
        s.map(PathBuf::from)
    }
}

fn pick_folder_dialog(hwnd: HWND) {
    let raw = hwnd.0 as usize;
    thread::spawn(move || unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() {
            let chosen = (|| -> Result<String> {
                let dlg: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
                let opts = dlg.GetOptions()?;
                dlg.SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
                dlg.Show(Some(HWND(raw as *mut c_void)))?;
                let item = dlg.GetResult()?;
                let p = item.GetDisplayName(SIGDN_FILESYSPATH)?;
                let s = p.to_string().unwrap_or_default();
                CoTaskMemFree(Some(p.0 as *const c_void));
                Ok(s)
            })()
            .ok()
            .filter(|s| !s.trim().is_empty());
            CoUninitialize();
            if let Some(dir) = chosen {
                PICKED_DIR.with(|slot| *slot.borrow_mut() = dir);
                let _ = PostMessageW(Some(HWND(raw as *mut c_void)), MSG_DIR_PICKED, WPARAM(0), LPARAM(0));
            }
        }
    });
}

fn is_webview2_installed() -> bool {
    let keys = [
        (HKEY_LOCAL_MACHINE, "SOFTWARE\\WOW6432Node\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"),
        (HKEY_LOCAL_MACHINE, "SOFTWARE\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"),
        (HKEY_CURRENT_USER, "Software\\Microsoft\\EdgeUpdate\\Clients\\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"),
    ];
    unsafe {
        for (root, sub) in keys {
            let sw = wide(sub);
            let mut hk = Default::default();
            if RegOpenKeyExW(root, PCWSTR(sw.as_ptr()), Some(0), KEY_READ, &mut hk).is_ok() {
                return true;
            }
        }
    }
    false
}

fn ensure_webview2_runtime() -> bool {
    if is_webview2_installed() {
        return true;
    }
    let bs = std::env::temp_dir().join("NEGATIVE-WebView2Bootstrapper.exe");
    let bs_str = bs.to_string_lossy().into_owned();
    let dl_ok = Command::new("powershell")
        .creation_flags(CREATE_NO_WINDOW)
        .args([
            "-NoProfile",
            "-WindowStyle",
            "Hidden",
            "-Command",
            &format!(
                "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12; Invoke-WebRequest -UseBasicParsing -Uri 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile '{}'",
                bs_str.replace('\'', "''")
            ),
        ])
        .status()
        .is_ok_and(|s| s.success());
    if dl_ok && bs.is_file() {
        let _ = Command::new(&bs).creation_flags(CREATE_NO_WINDOW).args(["/silent", "/install"]).status();
        let _ = fs::remove_file(&bs);
    }
    is_webview2_installed()
}

fn default_install_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Programs")
        .join("NEGATIVE")
}

unsafe fn send_js(msg: &str) {
    CTRL.with(|slot| {
        if let Some(c) = slot.borrow().as_ref() {
            if let Ok(core) = c.CoreWebView2() {
                let wmsg = wide(msg);
                let _ = core.PostWebMessageAsString(PCWSTR(wmsg.as_ptr()));
            }
        }
    });
}

fn create_shortcut(target: &Path, link_path: &Path, desc: &str) -> Result<()> {
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let target_w = wide(&target.to_string_lossy());
        let dir_w = wide(&target.parent().unwrap_or(Path::new("")).to_string_lossy());
        let desc_w = wide(desc);
        link.SetPath(PCWSTR(target_w.as_ptr()))?;
        link.SetWorkingDirectory(PCWSTR(dir_w.as_ptr()))?;
        link.SetDescription(PCWSTR(desc_w.as_ptr()))?;
        link.SetIconLocation(PCWSTR(target_w.as_ptr()), 0)?;
        let persist: IPersistFile = link.cast()?;
        if let Some(p) = link_path.parent() {
            let _ = fs::create_dir_all(p);
        }
        let link_w = wide(&link_path.to_string_lossy());
        persist.Save(PCWSTR(link_w.as_ptr()), true)?;
        Ok(())
    }
}

fn register_uninstall(exe: &Path, dir: &Path) {
    unsafe {
        let subkey = wide("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\NEGATIVEBrowser");
        let mut hkey = Default::default();
        if RegCreateKeyExW(
            HKEY_CURRENT_USER,
            PCWSTR(subkey.as_ptr()),
            Some(0),
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &mut hkey,
            None,
        )
        .is_ok()
        {
            let set_sz = |name: &str, val: &str| {
                let nw = wide(name);
                let vw = wide(val);
                let bytes = std::slice::from_raw_parts(vw.as_ptr() as *const u8, vw.len() * 2);
                let _ = RegSetValueExW(hkey, PCWSTR(nw.as_ptr()), Some(0), REG_SZ, Some(bytes));
            };
            set_sz("DisplayName", "NEGATIVE Browser");
            set_sz("DisplayVersion", "1.5.0");
            set_sz("Publisher", "NEGATIVE");
            set_sz("InstallLocation", &dir.to_string_lossy());
            set_sz("DisplayIcon", &exe.to_string_lossy());
            set_sz(
                "UninstallString",
                &format!("cmd /c rmdir /s /q \"{}\"", dir.to_string_lossy()),
            );
        }
    }
}

fn start_install(hwnd: HWND, desktop: bool, start_menu: bool, launch: bool, custom_dir: Option<String>) {
    let raw = hwnd.0 as usize;
    if let Some(d) = custom_dir.filter(|s| !s.trim().is_empty()) {
        INSTALL_PATH.with(|p| *p.borrow_mut() = PathBuf::from(d.trim()));
    }
    let dir = INSTALL_PATH.with(|p| p.borrow().clone());
    LAUNCH_AFTER.with(|l| *l.borrow_mut() = launch);

    thread::spawn(move || {
        let hwnd = HWND(raw as *mut c_void);
        let step = |pct: usize| unsafe {
            let _ = PostMessageW(Some(hwnd), MSG_INSTALL_PROGRESS, WPARAM(pct), LPARAM(0));
        };

        step(12);
        let sfx = detect_sfx_payload();
        if sfx.is_none() && !is_webview2_installed() {
            step(22);
            let _ = ensure_webview2_runtime();
        }

        // Close running NEGATIVE.exe cleanly if open
        let _ = Command::new("taskkill")
            .creation_flags(CREATE_NO_WINDOW)
            .args(["/F", "/IM", "NEGATIVE.exe", "/T"])
            .output();
        thread::sleep(std::time::Duration::from_millis(240));

        step(32);
        if let Err(e) = fs::create_dir_all(&dir) {
            LAST_ERR.with(|s| *s.borrow_mut() = format!("Klasör oluşturulamadı: {e}"));
            unsafe { let _ = PostMessageW(Some(hwnd), MSG_INSTALL_ERR, WPARAM(0), LPARAM(0)); }
            return;
        }

        let exe_path = dir.join("NEGATIVE.exe");
        step(45);
        if let Err(e) = fs::write(&exe_path, PAYLOAD) {
            LAST_ERR.with(|s| *s.borrow_mut() = format!("Dosya yazılamadı: {e}"));
            unsafe { let _ = PostMessageW(Some(hwnd), MSG_INSTALL_ERR, WPARAM(0), LPARAM(0)); }
            return;
        }

        if let Some((self_exe, offset, zip_len)) = sfx {
            step(62);
            let runtime_dest = dir.join("engine").join("chromium");
            if let Err(e) = extract_sfx_runtime(&self_exe, offset, zip_len, &runtime_dest) {
                LAST_ERR.with(|s| *s.borrow_mut() = e);
                unsafe { let _ = PostMessageW(Some(hwnd), MSG_INSTALL_ERR, WPARAM(0), LPARAM(0)); }
                return;
            }
        }

        step(88);
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
            if desktop {
                if let Some(desk) = known_folder(&FOLDERID_Desktop) {
                    let _ = create_shortcut(&exe_path, &desk.join("NEGATIVE.lnk"), "NEGATIVE Browser");
                }
            }
            if start_menu {
                if let Some(progs) = known_folder(&FOLDERID_Programs) {
                    let _ = create_shortcut(&exe_path, &progs.join("NEGATIVE.lnk"), "NEGATIVE Browser");
                }
            }
            register_uninstall(&exe_path, &dir);
            CoUninitialize();
        }

        thread::sleep(std::time::Duration::from_millis(200));
        step(100);
        unsafe { let _ = PostMessageW(Some(hwnd), MSG_INSTALL_DONE, WPARAM(0), LPARAM(0)); }
    });
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    match msg {
        WM_SIZE => {
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            CTRL.with(|slot| {
                if let Some(c) = slot.borrow().as_ref() {
                    let _ = c.SetBounds(rc);
                }
            });
            return LRESULT(0);
        }
        MSG_DIR_PICKED => {
            let dir = PICKED_DIR.with(|s| s.borrow().clone());
            if !dir.is_empty() {
                INSTALL_PATH.with(|p| *p.borrow_mut() = PathBuf::from(&dir));
                send_js(&format!("dir:{dir}"));
            }
            return LRESULT(0);
        }
        MSG_INSTALL_PROGRESS => {
            send_js(&format!("progress:{}", wp.0));
            return LRESULT(0);
        }
        MSG_INSTALL_DONE => {
            send_js("done");
            let auto_launch = LAUNCH_AFTER.with(|l| *l.borrow());
            if auto_launch {
                let exe = INSTALL_PATH.with(|p| p.borrow().join("NEGATIVE.exe"));
                let _ = Command::new(exe).spawn();
            }
            return LRESULT(0);
        }
        MSG_INSTALL_ERR => {
            let err = LAST_ERR.with(|s| s.borrow().clone());
            send_js(&format!("error:{err}"));
            return LRESULT(0);
        }
        WM_DESTROY => {
            PostQuitMessage(0);
            return LRESULT(0);
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, wp, lp)
}

unsafe fn run() -> Result<()> {
    let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    let instance = GetModuleHandleW(None)?.into();
    let cls_name = w!("NegativeModernSetup");
    let wc = WNDCLASSW {
        lpfnWndProc: Some(wndproc),
        hInstance: instance,
        lpszClassName: cls_name,
        hIcon: LoadIconW(Some(instance), PCWSTR(1 as *const u16)).unwrap_or_default(),
        hCursor: LoadCursorW(None, IDC_ARROW)?,
        hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
        ..Default::default()
    };
    if RegisterClassW(&wc) == 0 {
        return Err(Error::from_thread());
    }

    let w_px = 760i32;
    let h_px = 580i32;
    let sw = GetSystemMetrics(SM_CXSCREEN);
    let sh = GetSystemMetrics(SM_CYSCREEN);
    let x = ((sw - w_px) / 2).max(0);
    let y = ((sh - h_px) / 2).max(0);

    let hwnd = CreateWindowExW(
        WINDOW_EX_STYLE::default(),
        cls_name,
        w!("NEGATIVE Setup"),
        WS_POPUP | WS_MINIMIZEBOX | WS_CLIPCHILDREN,
        x, y, w_px, h_px,
        None, None, Some(instance), None,
    )?;

    let dark = 1i32;
    let corner = 2i32;
    let no_border = 0xFFFFFFFEu32 as i32;
    let backdrop = 1i32;
    let _ = DwmSetWindowAttribute(hwnd, 20, &dark, 4);
    let _ = DwmSetWindowAttribute(hwnd, 33, &corner, 4);
    let _ = DwmSetWindowAttribute(hwnd, 34, &no_border, 4);
    let _ = DwmSetWindowAttribute(hwnd, 38, &backdrop, 4);
    let rgn = CreateRoundRectRgn(0, 0, w_px + 1, h_px + 1, 52, 52);
    let _ = SetWindowRgn(hwnd, Some(rgn), true);

    let _ = ShowWindow(hwnd, SW_SHOW);
    let _ = UpdateWindow(hwnd);

    let tmp_profile = std::env::temp_dir().join("NEGATIVE-Setup-UI");
    let prof_w: Vec<u16> = tmp_profile.as_os_str().encode_wide().chain(Some(0)).collect();
    let default_dir = default_install_dir().to_string_lossy().into_owned();
    let is_offline = detect_sfx_payload().is_some();

    let env_cb = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(move |hr, env| {
        if hr.is_err() || env.is_none() {
            start_install(hwnd, true, true, true, None);
            return Ok(());
        }
        let env = env.unwrap();
        let dir_str = default_dir.clone();
        let ctrl_cb = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(move |hr, ctrl| {
            hr?;
            if let Some(ctrl) = ctrl {
                let mut rc = RECT::default();
                let _ = GetClientRect(hwnd, &mut rc);
                let _ = ctrl.SetBounds(rc);
                if let Ok(c2) = ctrl.cast::<ICoreWebView2Controller2>() {
                    let _ = c2.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR { A: 255, R: 12, G: 14, B: 24 });
                }
                let core = ctrl.CoreWebView2()?;
                let settings = core.Settings()?;
                let _ = settings.SetAreDefaultContextMenusEnabled(false);
                let _ = settings.SetAreDevToolsEnabled(false);
                let _ = settings.SetIsStatusBarEnabled(false);

                let mut tok = 0;
                core.add_WebMessageReceived(
                    &WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
                        if let Some(args) = args {
                            let mut p = PWSTR::null();
                            if args.TryGetWebMessageAsString(&mut p).is_ok() {
                                let msg = take_pwstr(p);
                                if msg == "close" {
                                    let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                                } else if msg == "min" {
                                    let _ = ShowWindow(hwnd, SW_MINIMIZE);
                                } else if msg == "drag" {
                                    let _ = windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture();
                                    let _ = SendMessageW(hwnd, WM_NCLBUTTONDOWN, Some(WPARAM(HTCAPTION as usize)), Some(LPARAM(0)));
                                } else if msg == "browse" {
                                    pick_folder_dialog(hwnd);
                                } else if let Some(rest) = msg.strip_prefix("install:") {
                                    let parts: Vec<&str> = rest.splitn(4, '|').collect();
                                    let desk = parts.first().copied() == Some("1");
                                    let startm = parts.get(1).copied() == Some("1");
                                    let launch = parts.get(2).copied() == Some("1");
                                    let cdir = parts.get(3).map(|s| (*s).to_owned());
                                    start_install(hwnd, desk, startm, launch, cdir);
                                } else if msg == "launch" {
                                    let exe = INSTALL_PATH.with(|p| p.borrow().join("NEGATIVE.exe"));
                                    let _ = Command::new(exe).spawn();
                                    let _ = PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
                                }
                            }
                        }
                        Ok(())
                    })),
                    &mut tok,
                )?;

                let edition_badge = if is_offline {
                    "v1.5.0 · FULL OFFLINE · 100% RUST"
                } else {
                    "v1.5.0 · SMART SETUP · 100% RUST"
                };
                let html = SETUP_HTML
                    .replace("__INSTALL_DIR__", &dir_str.replace('"', "&quot;"))
                    .replace("__EDITION_BADGE__", edition_badge);
                let whtml = wide(&html);
                core.NavigateToString(PCWSTR(whtml.as_ptr()))?;
                CTRL.with(|slot| *slot.borrow_mut() = Some(ctrl));
            }
            Ok(())
        }));
        env.CreateCoreWebView2Controller(hwnd, &ctrl_cb)
    }));

    CreateCoreWebView2EnvironmentWithOptions(
        PCWSTR::null(),
        PCWSTR(prof_w.as_ptr()),
        None::<&ICoreWebView2EnvironmentOptions>,
        &env_cb,
    )?;

    let mut msg = MSG::default();
    while GetMessageW(&mut msg, None, 0, 0).0 > 0 {
        let _ = TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    Ok(())
}

fn main() {
    unsafe {
        if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok() {
            let _ = run();
            CoUninitialize();
        }
    }
}

const SETUP_HTML: &str = r####"<!doctype html>
<html lang="tr">
<head>
<meta charset="utf-8">
<style>
*{box-sizing:border-box;user-select:none;-webkit-user-select:none}
html,body{margin:0;width:100%;height:100%;overflow:hidden;background:#0c0e18;font:14px 'Segoe UI Variable','Segoe UI',system-ui,sans-serif;color:#f3f6ff;-webkit-font-smoothing:antialiased}
.shell{
 position:relative;width:100%;height:100%;border-radius:26px;overflow:hidden;
 background:radial-gradient(ellipse at 14% 0%,rgba(232,62,108,.28),transparent 54%),radial-gradient(ellipse at 88% 100%,rgba(56,189,248,.22),transparent 56%),linear-gradient(150deg,rgba(12,14,24,.96),rgba(16,20,34,.98));
 border:1px solid rgba(255,255,255,.14);
 box-shadow:inset 0 1px 0 rgba(255,255,255,.16);
 display:flex;flex-direction:column;
 animation:shellIn .42s cubic-bezier(.16,1,.3,1) both
}
@keyframes shellIn{from{opacity:0;transform:scale(.95) translateY(8px)}to{opacity:1;transform:none}}
@keyframes floatOrb{0%,100%{transform:translate(0,0) scale(1)}50%{transform:translate(18px,-14px) scale(1.08)}}
@keyframes pulseHalo{0%,100%{box-shadow:0 0 0 0 rgba(232,62,108,.35),0 18px 44px rgba(232,62,108,.25)}50%{box-shadow:0 0 0 14px rgba(232,62,108,0),0 22px 54px rgba(56,189,248,.3)}}
@keyframes slideIn{from{opacity:0;transform:translateX(26px) scale(.98)}to{opacity:1;transform:none}}
@keyframes shimmer{0%{background-position:200% 0}100%{background-position:-200% 0}}
@keyframes popCheck{0%{transform:scale(.4) rotate(-18deg);opacity:0}70%{transform:scale(1.12) rotate(4deg);opacity:1}100%{transform:scale(1) rotate(0)}}

.orb{position:absolute;border-radius:50%;filter:blur(58px);pointer-events:none;z-index:0;animation:floatOrb 9s ease-in-out infinite}
.orb.a{width:280px;height:280px;left:-60px;top:-70px;background:rgba(232,62,108,.32)}
.orb.b{width:300px;height:300px;right:-70px;bottom:-80px;background:rgba(56,189,248,.26);animation-delay:-4.5s}

.titlebar{position:relative;z-index:5;height:52px;padding:0 20px;display:flex;align-items:center;justify-content:space-between;border-bottom:1px solid rgba(255,255,255,.07);cursor:grab}
.titlebar:active{cursor:grabbing}
.lights{display:flex;align-items:center;gap:9px}
.dot{width:14px;height:14px;border-radius:50%;border:0;padding:0;display:grid;place-items:center;cursor:pointer;transition:transform .16s cubic-bezier(.22,1.4,.36,1),filter .15s;box-shadow:inset 0 1px 0 rgba(255,255,255,.35),0 2px 6px rgba(0,0,0,.35)}
.dot svg{width:8px;height:8px;stroke-width:2.1;stroke-linecap:round;fill:none;opacity:0;transition:opacity .14s}
.lights:hover .dot svg{opacity:.92}
.dot:hover{transform:scale(1.14);filter:brightness(1.08)}
.dot:active{transform:scale(.92)}
.dot.r{background:#FF5F56}.dot.r svg{stroke:#680804}
.dot.y{background:#FFBD2E}.dot.y svg{stroke:#7A4E00}
.dot.g{background:#27C93F}.dot.g svg{stroke:#0B5316}

.langs{display:flex;gap:5px;padding:3px;border-radius:999px;background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.1)}
.langs button{border:0;background:transparent;color:#a5b4cf;font:600 11.5px inherit;padding:5px 11px;border-radius:999px;cursor:pointer;transition:all .18s cubic-bezier(.22,1,.36,1)}
.langs button:hover{color:#fff}
.langs button.on{background:rgba(255,255,255,.14);color:#fff;box-shadow:0 2px 10px rgba(0,0,0,.22)}

.stage{position:relative;z-index:2;flex:1;min-height:0;padding:20px 32px 22px;display:flex;flex-direction:column;justify-content:space-between}
.step{display:none;flex-direction:column;flex:1;min-height:0;justify-content:space-between;animation:slideIn .36s cubic-bezier(.16,1,.3,1) both}
.step.on{display:flex}
.step>div:first-child{flex:1;min-height:0;overflow-y:auto;padding-right:2px}

.hero{display:flex;align-items:center;gap:22px;margin-top:6px}
.emblem{width:84px;height:84px;border-radius:26px;flex:none;display:grid;place-items:center;background:linear-gradient(145deg,#e83e6c,#7c3aed 65%,#38bdf8);border:1px solid rgba(255,255,255,.26);animation:pulseHalo 3.6s ease-in-out infinite}
.emblem svg{width:44px;height:44px;fill:none;stroke:#fff;stroke-width:2.3;stroke-linecap:round;stroke-linejoin:round}
.hero h1{margin:0 0 6px;font-size:30px;font-weight:800;letter-spacing:-.03em}
.hero p{margin:0;color:#a7b6d2;font-size:14px;line-height:1.5}
.pill-ver{display:inline-block;margin-bottom:8px;padding:4px 11px;border-radius:999px;font-size:11px;font-weight:700;letter-spacing:.05em;background:rgba(232,62,108,.18);border:1px solid rgba(255,120,160,.38);color:#ffc0d3}

.cards{display:grid;grid-template-columns:repeat(3,1fr);gap:12px;margin:22px 0}
.card{padding:16px;border-radius:20px;background:rgba(255,255,255,.045);border:1px solid rgba(255,255,255,.1);backdrop-filter:blur(14px);transition:transform .2s cubic-bezier(.22,1.4,.36,1),border-color .2s,background .2s}
.card:hover{transform:translateY(-4px);border-color:rgba(125,211,252,.4);background:rgba(255,255,255,.075)}
.card b{display:block;font-size:14px;margin:8px 0 4px}
.card span{display:block;font-size:12px;color:#9db0ce;line-height:1.4}
.card .ic{width:34px;height:34px;border-radius:12px;display:grid;place-items:center;font-size:16px;background:rgba(255,255,255,.08)}

.path-row{display:flex;gap:8px;align-items:center}
.path-in{flex:1;min-width:0;padding:11px 14px;border-radius:14px;background:rgba(0,0,0,.3);border:1px solid rgba(255,255,255,.14);font:12.5px Consolas,monospace;color:#bae6fd;outline:none;user-select:text;-webkit-user-select:text}
.path-in:focus{border-color:#38bdf8}
.path-btn{flex:none;border:1px solid rgba(255,255,255,.16);background:rgba(255,255,255,.09);color:#f0f9ff;border-radius:14px;padding:11px 15px;font:600 12.5px inherit;cursor:pointer;transition:background .15s}
.path-btn:hover{background:rgba(255,255,255,.18)}

.opts{display:grid;gap:8px;margin:12px 0}
.opt{display:flex;align-items:center;justify-content:space-between;gap:14px;padding:11px 16px;border-radius:16px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.1);cursor:pointer;transition:border-color .16s,background .16s}
.opt:hover{border-color:rgba(255,255,255,.22);background:rgba(255,255,255,.08)}
.opt small{display:block;color:#94a7c6;font-size:12px;margin-top:2px}
.opt input[type=checkbox]{appearance:none;-webkit-appearance:none;width:46px;height:26px;border-radius:999px;background:rgba(255,255,255,.14);position:relative;cursor:pointer;transition:background .2s;flex:none}
.opt input[type=checkbox]::after{content:'';position:absolute;top:3px;left:3px;width:20px;height:20px;border-radius:50%;background:#fff;transition:transform .22s cubic-bezier(.22,1.4,.36,1);box-shadow:0 2px 6px rgba(0,0,0,.35)}
.opt input[type=checkbox]:checked{background:linear-gradient(135deg,#e83e6c,#38bdf8)}
.opt input[type=checkbox]:checked::after{transform:translateX(20px)}

.prog-wrap{display:flex;flex-direction:column;align-items:center;justify-content:center;flex:1;text-align:center;gap:16px}
.bar{width:100%;max-width:500px;height:14px;border-radius:999px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.12);overflow:hidden;padding:2px}
.fill{height:100%;width:0%;border-radius:999px;background:linear-gradient(90deg,#e83e6c,#a78bfa,#38bdf8,#e83e6c);background-size:200% 100%;animation:shimmer 1.8s linear infinite;transition:width .35s cubic-bezier(.22,1,.36,1)}
.done-badge{width:82px;height:82px;border-radius:50%;display:grid;place-items:center;font-size:38px;background:linear-gradient(135deg,#22c55e,#38bdf8);color:#041612;box-shadow:0 14px 40px rgba(34,197,94,.38);animation:popCheck .5s cubic-bezier(.22,1.5,.36,1) both}

.foot{flex:none;position:relative;z-index:10;display:flex;align-items:center;justify-content:space-between;gap:12px;margin-top:12px;padding-top:4px}
.dots{display:flex;gap:7px}
.dots i{width:8px;height:8px;border-radius:999px;background:rgba(255,255,255,.2);transition:all .24s}
.dots i.on{width:24px;background:linear-gradient(90deg,#e83e6c,#38bdf8)}
.btns{display:flex;gap:10px}
.btn{border:0;border-radius:16px;padding:12px 24px;font:650 14px inherit;cursor:pointer;transition:transform .16s cubic-bezier(.22,1.4,.36,1),filter .16s,background .16s}
.btn:hover{transform:translateY(-2px)}
.btn:active{transform:scale(.96)}
.btn.sec{background:rgba(255,255,255,.08);color:#dce6f7;border:1px solid rgba(255,255,255,.12)}
.btn.sec:hover{background:rgba(255,255,255,.14)}
.btn.pri{background:linear-gradient(135deg,#e83e6c,#8b5cf6 58%,#38bdf8);color:#fff;box-shadow:0 10px 30px rgba(232,62,108,.34)}
.btn.pri:hover{filter:brightness(1.1)}
</style>
</head>
<body>
<div class="shell">
 <div class="orb a"></div><div class="orb b"></div>
 <div class="titlebar" id="dragBar">
  <div class="lights">
   <button class="dot r" id="bClose" title="Kapat"><svg viewBox="0 0 12 12"><path d="M3 3l6 6M9 3L3 9"/></svg></button>
   <button class="dot y" id="bMin" title="Küçült"><svg viewBox="0 0 12 12"><path d="M2.5 6h7"/></svg></button>
   <button class="dot g" title="NEGATIVE"><svg viewBox="0 0 12 12"><path d="M6 2.5v7M2.5 6h7"/></svg></button>
  </div>
  <div class="langs">
   <button data-l="tr" class="on">Türkçe</button>
   <button data-l="en">English</button>
   <button data-l="ru">Русский</button>
  </div>
 </div>

 <div class="stage">
  <section class="step on" id="s1">
   <div>
    <div class="hero">
     <div class="emblem"><svg viewBox="0 0 24 24"><path d="M13 2L4 14h7l-1 8 9-12h-7l1-8z"/></svg></div>
     <div>
      <span class="pill-ver">__EDITION_BADGE__</span>
      <h1 data-i="title">NEGATIVE Kurulum</h1>
      <p data-i="sub">Ultra hızlı, hafif ve gizlilik odaklı yeni nesil tarayıcınızı birkaç saniyede kurun.</p>
     </div>
    </div>
    <div class="cards">
     <div class="card"><div class="ic">⚡</div><b data-i="c1t">1ms Turbo Motor</b><span data-i="c1d">Yüksek CPU önceliği ve anlık sayfa yükleme.</span></div>
     <div class="card"><div class="ic">🛡</div><b data-i="c2t">Dahili Kalkanlar</b><span data-i="c2d">Reklam, izleyici ve parmak izi koruması.</span></div>
     <div class="card"><div class="ic">🧩</div><b data-i="c3t">Chrome Eklentileri</b><span data-i="c3d">Tema ve araç çubuğu eklentileri tam destekli.</span></div>
    </div>
   </div>
   <div class="foot">
    <div class="dots"><i class="on"></i><i></i><i></i></div>
    <div class="btns"><button class="btn pri" id="next1" data-i="continue">Devam Et →</button></div>
   </div>
  </section>

  <section class="step" id="s2">
   <div>
    <h1 style="margin:0 0 6px;font-size:24px" data-i="optTitle">Kurulum Seçenekleri</h1>
    <p style="margin:0 0 12px;color:#9eb0ce" data-i="optSub">Kurulum konumunu ve kısayol tercihlerini seçin.</p>
    <div class="path-row">
     <input class="path-in" id="dirInput" value="__INSTALL_DIR__">
     <button type="button" class="path-btn" id="browseBtn" data-i="browse">Değiştir…</button>
    </div>
    <div class="opts">
     <label class="opt"><div><b data-i="desk">Masaüstü kısayolu oluştur</b><small data-i="deskSub">NEGATIVE simgesini masaüstüne ekler</small></div><input type="checkbox" id="chkDesk" checked></label>
     <label class="opt"><div><b data-i="startm">Başlat Menüsü kısayolu</b><small data-i="startmSub">Windows aramasında hızlıca bulunur</small></div><input type="checkbox" id="chkStart" checked></label>
     <label class="opt"><div><b data-i="launchOpt">Kurulum bitince NEGATIVE'i aç</b><small data-i="launchSub">0 bilgili temiz başlangıç ile hemen başlar</small></div><input type="checkbox" id="chkLaunch" checked></label>
    </div>
   </div>
   <div class="foot">
    <div class="dots"><i></i><i class="on"></i><i></i></div>
    <div class="btns">
     <button class="btn sec" id="back2" data-i="back">← Geri</button>
     <button class="btn pri" id="doInstall" data-i="installNow">Şimdi Kur</button>
    </div>
   </div>
  </section>

  <section class="step" id="s3">
   <div class="prog-wrap" id="progArea">
    <div class="emblem"><svg viewBox="0 0 24 24"><path d="M13 2L4 14h7l-1 8 9-12h-7l1-8z"/></svg></div>
    <h1 style="margin:0;font-size:24px" id="progTitle" data-i="installing">NEGATIVE Kuruluyor...</h1>
    <div class="bar"><div class="fill" id="progFill"></div></div>
    <div style="color:#9eb0ce;font-variant-numeric:tabular-nums" id="progPct">0%</div>
   </div>
   <div class="prog-wrap" id="doneArea" style="display:none">
    <div class="done-badge">✓</div>
    <h1 style="margin:0;font-size:26px" data-i="doneTitle">Kurulum Tamamlandı!</h1>
    <p style="margin:0;color:#9eb0ce;max-width:440px" data-i="doneSub">NEGATIVE Browser bilgisayarınıza başarıyla kuruldu. Hemen keşfetmeye başlayabilirsiniz.</p>
   </div>
   <div class="foot">
    <div class="dots"><i></i><i></i><i class="on"></i></div>
    <div class="btns" id="doneBtns" style="display:none">
     <button class="btn sec" id="closeDone" data-i="close">Kapat</button>
     <button class="btn pri" id="launchBtn" data-i="openNow">NEGATIVE'i Başlat →</button>
    </div>
   </div>
  </section>
 </div>
</div>

<script>
const post=m=>chrome.webview.postMessage(m);
const T={
 tr:{title:'NEGATIVE Kurulum',sub:'Ultra hızlı, hafif ve gizlilik odaklı yeni nesil tarayıcınızı birkaç saniyede kurun.',c1t:'1ms Turbo Motor',c1d:'Yüksek CPU önceliği ve anlık sayfa yükleme.',c2t:'Dahili Kalkanlar',c2d:'Reklam, izleyici ve parmak izi koruması.',c3t:'Chrome Eklentileri',c3d:'Tema ve araç çubuğu eklentileri tam destekli.',continue:'Devam Et →',optTitle:'Kurulum Seçenekleri',optSub:'Kurulum konumunu ve kısayol tercihlerini seçin.',browse:'Değiştir…',desk:'Masaüstü kısayolu oluştur',deskSub:'NEGATIVE simgesini masaüstüne ekler',startm:'Başlat Menüsü kısayolu',startmSub:'Windows aramasında hızlıca bulunur',launchOpt:"Kurulum bitince NEGATIVE'i aç",launchSub:'0 bilgili temiz başlangıç ile hemen başlar',back:'← Geri',installNow:'Şimdi Kur',installing:'NEGATIVE Kuruluyor...',doneTitle:'Kurulum Tamamlandı!',doneSub:'NEGATIVE Browser bilgisayarınıza başarıyla kuruldu. Hemen keşfetmeye başlayabilirsiniz.',close:'Kapat',openNow:"NEGATIVE'i Başlat →"},
 en:{title:'Install NEGATIVE',sub:'Install your ultra-fast, lightweight, privacy-first Rust browser in seconds.',c1t:'1ms Turbo Engine',c1d:'High CPU priority and instant page response.',c2t:'Built-in Shields',c2d:'Ad, tracker, and fingerprint protection.',c3t:'Chrome Extensions',c3d:'Themes and toolbar extensions fully supported.',continue:'Continue →',optTitle:'Setup Options',optSub:'Choose installation folder and shortcut preferences.',browse:'Browse…',desk:'Create Desktop shortcut',deskSub:'Places the NEGATIVE icon on your desktop',startm:'Start Menu shortcut',startmSub:'Quickly launch from Windows Search',launchOpt:'Launch NEGATIVE when finished',launchSub:'Starts immediately with a clean 0-data profile',back:'← Back',installNow:'Install Now',installing:'Installing NEGATIVE...',doneTitle:'Installation Complete!',doneSub:'NEGATIVE Browser has been installed cleanly. Ready to browse at full speed.',close:'Close',openNow:'Launch NEGATIVE →'},
 ru:{title:'Установка NEGATIVE',sub:'Установите сверхбыстрый, лёгкий и приватный браузер на Rust за пару секунд.',c1t:'Турбо-движок 1мс',c1d:'Высокий приоритет ЦП и мгновенный отклик.',c2t:'Встроенные щиты',c2d:'Защита от рекламы, трекеров и отпечатков.',c3t:'Расширения Chrome',c3d:'Полная поддержка тем и кнопок на панели.',continue:'Продолжить →',optTitle:'Параметры установки',optSub:'Выберите папку установки и нужные ярлыки.',browse:'Обзор…',desk:'Создать ярлык на рабочем столе',deskSub:'Добавит значок NEGATIVE на рабочий стол',startm:'Ярлык в меню «Пуск»',startmSub:'Быстрый запуск через поиск Windows',launchOpt:'Запустить NEGATIVE после установки',launchSub:'Откроется с чистым профилем без лишних данных',back:'← Назад',installNow:'Установить',installing:'Установка NEGATIVE...',doneTitle:'Установка завершена!',doneSub:'NEGATIVE Browser успешно установлен. Можно начинать работу на полной скорости.',close:'Закрыть',openNow:'Запустить NEGATIVE →'}
};
function setLang(l){
 document.documentElement.lang=l;
 document.querySelectorAll('.langs button').forEach(b=>b.classList.toggle('on',b.dataset.l===l));
 const dict=T[l]||T.tr;
 document.querySelectorAll('[data-i]').forEach(el=>{if(dict[el.dataset.i])el.textContent=dict[el.dataset.i];});
}
document.querySelectorAll('.langs button').forEach(b=>b.onclick=()=>setLang(b.dataset.l));
document.getElementById('bClose').onclick=()=>post('close');
document.getElementById('bMin').onclick=()=>post('min');
document.getElementById('closeDone').onclick=()=>post('close');
document.getElementById('launchBtn').onclick=()=>post('launch');
document.getElementById('browseBtn').onclick=()=>post('browse');
document.getElementById('dragBar').addEventListener('pointerdown',e=>{if(e.button===0&&!e.target.closest('button'))post('drag');});

function goStep(n){
 document.querySelectorAll('.step').forEach((s,i)=>s.classList.toggle('on',i===n-1));
}
document.getElementById('next1').onclick=()=>goStep(2);
document.getElementById('back2').onclick=()=>goStep(1);
document.getElementById('doInstall').onclick=()=>{
 goStep(3);
 const d=document.getElementById('chkDesk').checked?'1':'0';
 const s=document.getElementById('chkStart').checked?'1':'0';
 const l=document.getElementById('chkLaunch').checked?'1':'0';
 const dir=document.getElementById('dirInput').value.trim();
 post('install:'+d+'|'+s+'|'+l+'|'+dir);
};

chrome.webview.addEventListener('message',({data})=>{
 if(data.startsWith('dir:')){
  document.getElementById('dirInput').value=data.slice(4);
 }else if(data.startsWith('progress:')){
  const p=data.slice(9);
  document.getElementById('progFill').style.width=p+'%';
  document.getElementById('progPct').textContent=p+'%';
 }else if(data==='done'){
  document.getElementById('progArea').style.display='none';
  document.getElementById('doneArea').style.display='flex';
  document.getElementById('doneBtns').style.display='flex';
 }else if(data.startsWith('error:')){
  document.getElementById('progTitle').textContent=data.slice(6);
 }
});
</script>
</body>
</html>
"####;
