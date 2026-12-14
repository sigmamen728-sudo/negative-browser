use crate::BRAND;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
    CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, IShellLinkW, SHGetKnownFolderPath, ShellExecuteW, ShellLink, KF_FLAG_DEFAULT,
};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        hkey: isize,
        subkey: *const u16,
        reserved: u32,
        class: *const u16,
        options: u32,
        sam: u32,
        security: *const core::ffi::c_void,
        result: *mut isize,
        disposition: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        hkey: isize,
        value_name: *const u16,
        reserved: u32,
        kind: u32,
        data: *const u8,
        cb_data: u32,
    ) -> i32;
    fn RegCloseKey(hkey: isize) -> i32;
}

const HKEY_CURRENT_USER: isize = 0x80000001u32 as isize;
const KEY_SET_VALUE: u32 = 0x0002;
const KEY_CREATE_SUB_KEY: u32 = 0x0004;
const REG_SZ: u32 = 1;

fn wide_str(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

fn wide_path(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(Some(0)).collect()
}

fn reg_set_sz(subkey: &str, name: &str, data: &str) -> std::io::Result<()> {
    let subkey_w = wide_str(subkey);
    let name_w = wide_str(name);
    let data_w = wide_str(data);
    let mut hkey: isize = 0;
    let mut disp: u32 = 0;
    let rc = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey_w.as_ptr(),
            0,
            core::ptr::null(),
            0,
            KEY_SET_VALUE | KEY_CREATE_SUB_KEY,
            core::ptr::null(),
            &mut hkey,
            &mut disp,
        )
    };
    if rc != 0 {
        return Err(std::io::Error::from_raw_os_error(rc));
    }
    let set_rc = unsafe {
        RegSetValueExW(
            hkey,
            name_w.as_ptr(),
            0,
            REG_SZ,
            data_w.as_ptr() as *const u8,
            (data_w.len() * 2) as u32,
        )
    };
    unsafe { RegCloseKey(hkey) };
    if set_rc != 0 {
        return Err(std::io::Error::from_raw_os_error(set_rc));
    }
    Ok(())
}

fn desktop_dir() -> std::io::Result<PathBuf> {
    unsafe {
        let raw: PWSTR = SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let path = raw
            .to_string()
            .map(PathBuf::from)
            .map_err(|e| std::io::Error::other(e.to_string()));
        CoTaskMemFree(Some(raw.0 as *const core::ffi::c_void));
        path
    }
}

fn create_desktop_shortcut(exe: &Path) -> std::io::Result<()> {
    let link_path = desktop_dir()?.join(format!("{BRAND}.lnk"));
    if link_path.exists() {
        return Ok(());
    }
    let exe_w = wide_path(exe);
    let link_w = wide_path(&link_path);
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        link.SetPath(PCWSTR(exe_w.as_ptr()))
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        link.SetIconLocation(PCWSTR(exe_w.as_ptr()), 0)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        let file: IPersistFile = link
            .cast()
            .map_err(|e| std::io::Error::other(e.to_string()))?;
        file.Save(PCWSTR(link_w.as_ptr()), true)
            .map_err(|e| std::io::Error::other(e.to_string()))?;
    }
    Ok(())
}

fn register_default_browser(exe: &Path) -> std::io::Result<()> {
    let exe_s = exe.to_string_lossy();
    let client = format!(r"Software\Clients\StartMenuInternet\{BRAND}");
    let prog = format!("{BRAND}.Url");
    let open_cmd = format!("\"{exe_s}\" \"%1\"");
    let plain_cmd = format!("\"{exe_s}\"");
    let icon = format!("{exe_s},0");
    let desc = format!("{BRAND} Web Browser");
    let url_name = format!("{BRAND} URL");
    let caps = format!(r"{client}\Capabilities");

    reg_set_sz(&client, "", BRAND)?;
    reg_set_sz(&format!(r"{client}\shell\open\command"), "", &plain_cmd)?;
    reg_set_sz(&format!(r"{client}\DefaultIcon"), "", &icon)?;
    reg_set_sz(&caps, "ApplicationName", BRAND)?;
    reg_set_sz(&caps, "ApplicationDescription", &desc)?;
    reg_set_sz(&format!(r"{caps}\URLAssociations"), "http", &prog)?;
    reg_set_sz(&format!(r"{caps}\URLAssociations"), "https", &prog)?;
    reg_set_sz(&format!(r"Software\Classes\{prog}"), "", &url_name)?;
    reg_set_sz(&format!(r"Software\Classes\{prog}"), "URL Protocol", "")?;
    reg_set_sz(
        &format!(r"Software\Classes\{prog}\shell\open\command"),
        "",
        &open_cmd,
    )?;
    reg_set_sz(r"Software\RegisteredApplications", BRAND, &caps)?;

    let target = wide_str("ms-settings:defaultapps");
    let verb = wide_str("open");
    unsafe {
        ShellExecuteW(
            None,
            PCWSTR(verb.as_ptr()),
            PCWSTR(target.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        );
    }
    Ok(())
}

pub fn apply(shortcut: bool, default_browser: bool) -> Receiver<String> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let result = configure(shortcut, default_browser);
        let message = match result {
            Ok(()) if default_browser => format!("Windows ayarlarında {BRAND} uygulamasını seçin."),
            Ok(()) => "Masaüstü kısayolu oluşturuldu.".into(),
            Err(error) => format!("Windows kurulumu tamamlanamadı. {error}"),
        };
        let _ = tx.send(message);
    });
    rx
}

fn configure(shortcut: bool, default_browser: bool) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    let res = (|| -> std::io::Result<()> {
        if shortcut {
            create_desktop_shortcut(&exe)?;
        }
        if default_browser {
            register_default_browser(&exe)?;
        }
        Ok(())
    })();
    unsafe { CoUninitialize() };
    res
}
