//! Pure-Rust, zero-dependency static bootstrapper for NEGATIVE Browser on Linux.
//!
//! Because a GUI binary linked against GTK3/WebKitGTK fails inside the ELF dynamic
//! linker (`ld-linux`) before `main()` when runtime libraries are missing, this tiny
//! static launcher runs first, checks required shared libraries, automatically installs
//! missing packages using the distro's package manager (with native `pkexec` dialog
//! or `sudo` terminal prompt), and then `exec`s `negative-bin` with zero overhead.

use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const REQUIRED_LIBS: &[&str] = &[
    "libwebkit2gtk-4.1.so.0",
    "libjavascriptcoregtk-4.1.so.0",
    "libgtk-3.so.0",
    "libgdk-3.so.0",
    "libsoup-3.0.so.0",
    "libglib-2.0.so.0",
    "libgobject-2.0.so.0",
    "libgio-2.0.so.0",
    "libcairo.so.2",
    "libpango-1.0.so.0",
    "libatk-1.0.so.0",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PkgManager {
    Apt,
    Dnf,
    Yum,
    Pacman,
    Zypper,
    Apk,
    Xbps,
    Emerge,
    Eopkg,
}

impl PkgManager {
    fn label(self) -> &'static str {
        match self {
            Self::Apt => "APT (Debian/Ubuntu/Mint)",
            Self::Dnf => "DNF (Fedora/RHEL)",
            Self::Yum => "YUM (CentOS/RHEL)",
            Self::Pacman => "Pacman (Arch/Manjaro)",
            Self::Zypper => "Zypper (openSUSE)",
            Self::Apk => "APK (Alpine)",
            Self::Xbps => "XBPS (Void Linux)",
            Self::Emerge => "Portage (Gentoo)",
            Self::Eopkg => "eopkg (Solus)",
        }
    }

    fn install_shell_cmd(self) -> &'static str {
        match self {
            Self::Apt => {
                "export DEBIAN_FRONTEND=noninteractive; \
                 apt-get update && \
                 GTK_PKG=libgtk-3-0; apt-cache show libgtk-3-0t64 >/dev/null 2>&1 && GTK_PKG=libgtk-3-0t64; \
                 GLIB_PKG=libglib2.0-0; apt-cache show libglib2.0-0t64 >/dev/null 2>&1 && GLIB_PKG=libglib2.0-0t64; \
                 apt-get install -y libwebkit2gtk-4.1-0 libjavascriptcoregtk-4.1-0 \"$GTK_PKG\" libsoup-3.0-0 \"$GLIB_PKG\" curl ca-certificates && \
                 (apt-get install -y libayatana-appindicator3-1 >/dev/null 2>&1 || true)"
            }
            Self::Dnf => {
                "dnf install -y webkit2gtk4.1 gtk3 libsoup3 glib2 cairo pango atk curl ca-certificates && \
                 (dnf install -y libayatana-appindicator-gtk3 >/dev/null 2>&1 || true)"
            }
            Self::Yum => {
                "yum install -y webkit2gtk4.1 gtk3 libsoup3 glib2 cairo pango atk curl ca-certificates"
            }
            Self::Pacman => {
                "pacman -S --needed --noconfirm webkit2gtk-4.1 gtk3 libsoup3 glib2 cairo pango atk curl ca-certificates"
            }
            Self::Zypper => {
                "zypper --non-interactive install libwebkit2gtk-4_1-0 libgtk-3-0 libsoup-3_0-0 libglib-2_0-0 curl ca-certificates"
            }
            Self::Apk => {
                "apk add webkit2gtk-4.1 gtk+3.0 libsoup3 glib cairo pango atk curl ca-certificates"
            }
            Self::Xbps => {
                "xbps-install -Sy webkit2gtk gtk+3 libsoup3 glib cairo pango atk curl ca-certificates"
            }
            Self::Emerge => {
                "emerge --ask=n net-libs/webkit-gtk:4.1 x11-libs/gtk+:3 net-misc/curl"
            }
            Self::Eopkg => {
                "eopkg install -y libwebkit2gtk41 libgtk-3 libsoup3 curl"
            }
        }
    }
}

fn find_in_path(bin: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(bin);
        if candidate.is_file() {
            if let Ok(meta) = fs::metadata(&candidate) {
                if meta.permissions().mode() & 0o111 != 0 {
                    return Some(candidate);
                }
            }
        }
    }
    for fallback in ["/usr/bin", "/bin", "/usr/sbin", "/sbin", "/usr/local/bin"] {
        let candidate = Path::new(fallback).join(bin);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn detect_pkg_manager() -> Option<PkgManager> {
    let candidates = [
        ("apt-get", PkgManager::Apt),
        ("dnf", PkgManager::Dnf),
        ("pacman", PkgManager::Pacman),
        ("zypper", PkgManager::Zypper),
        ("apk", PkgManager::Apk),
        ("xbps-install", PkgManager::Xbps),
        ("eopkg", PkgManager::Eopkg),
        ("emerge", PkgManager::Emerge),
        ("yum", PkgManager::Yum),
    ];
    for (bin, mgr) in candidates {
        if find_in_path(bin).is_some() {
            return Some(mgr);
        }
    }
    None
}

fn parse_ldd_missing(output: &str) -> Vec<String> {
    let mut missing = Vec::new();
    for line in output.lines() {
        let trimmed = line.trim();
        if let Some((lib, rest)) = trimmed.split_once("=>") {
            if rest.trim() == "not found" {
                let name = lib.trim();
                if !name.is_empty() && !missing.iter().any(|m: &String| m == name) {
                    missing.push(name.to_string());
                }
            }
        }
    }
    missing
}

fn find_missing_via_ldconfig_and_dirs() -> Vec<String> {
    let ldconfig_out = Command::new("ldconfig")
        .arg("-p")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();

    let search_dirs = [
        "/lib",
        "/usr/lib",
        "/usr/lib64",
        "/usr/local/lib",
        "/lib/x86_64-linux-gnu",
        "/usr/lib/x86_64-linux-gnu",
        "/lib/aarch64-linux-gnu",
        "/usr/lib/aarch64-linux-gnu",
        "/lib/i386-linux-gnu",
        "/usr/lib/i386-linux-gnu",
    ];

    let mut missing = Vec::new();
    for lib in REQUIRED_LIBS {
        let in_cache = ldconfig_out.contains(lib);
        let on_disk = search_dirs.iter().any(|d| Path::new(d).join(lib).exists());
        if !in_cache && !on_disk {
            missing.push((*lib).to_string());
        }
    }
    missing
}

fn missing_libraries(target_bin: &Path) -> Vec<String> {
    if let Ok(out) = Command::new("ldd").arg(target_bin).output() {
        let combined = format!(
            "{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        let parsed = parse_ldd_missing(&combined);
        if !parsed.is_empty() {
            return parsed;
        }
        // Only trust empty ldd output if ldd actually succeeded and printed library lines.
        if out.status.success() && combined.contains(".so") {
            return Vec::new();
        }
    }
    find_missing_via_ldconfig_and_dirs()
}

fn is_root() -> bool {
    if let Ok(status) = fs::read_to_string("/proc/self/status") {
        for line in status.lines() {
            if let Some(rest) = line.strip_prefix("Uid:") {
                if let Some(euid) = rest.split_whitespace().nth(1) {
                    return euid == "0";
                }
            }
        }
    }
    Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim() == "0")
        .unwrap_or(false)
}

fn has_gui() -> bool {
    env::var_os("DISPLAY").is_some_and(|v| !v.is_empty())
        || env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty())
}

fn stdin_is_tty() -> bool {
    Command::new("sh")
        .args(["-c", "test -t 0"])
        .stdin(Stdio::inherit())
        .status()
        .is_ok_and(|s| s.success())
}

fn notify(title: &str, body: &str) {
    if has_gui() && find_in_path("notify-send").is_some() {
        let _ = Command::new("notify-send").args([title, body]).spawn();
    }
}

fn show_error_dialog(message: &str) {
    eprintln!("{message}");
    if !has_gui() {
        return;
    }
    if find_in_path("zenity").is_some() {
        let _ = Command::new("zenity")
            .args(["--error", "--title=NEGATIVE Browser", "--text", message, "--width=460"])
            .status();
    } else if find_in_path("kdialog").is_some() {
        let _ = Command::new("kdialog")
            .args(["--title", "NEGATIVE Browser", "--error", message])
            .status();
    }
}

fn install_in_terminal(script: &str) -> Option<bool> {
    let wrapped = format!(
        "echo '[NEGATIVE] Installing required system packages...'; \
         {script}; RC=$?; \
         if [ \"$RC\" -eq 0 ]; then \
           echo '[NEGATIVE] Done! Starting NEGATIVE Browser...'; sleep 1; \
         else \
           echo '[NEGATIVE] Package installation failed (exit '$RC'). Press Enter to close.'; \
           read _ ; \
         fi; exit \"$RC\""
    );
    let elev = if find_in_path("sudo").is_some() {
        format!("sudo sh -c '{}'", wrapped.replace('\'', "'\"'\"'"))
    } else if find_in_path("doas").is_some() {
        format!("doas sh -c '{}'", wrapped.replace('\'', "'\"'\"'"))
    } else {
        format!("su -c '{}'", wrapped.replace('\'', "'\"'\"'"))
    };

    let terminals: &[(&str, &[&str])] = &[
        ("x-terminal-emulator", &["-e", "sh", "-c"]),
        ("gnome-terminal", &["--", "sh", "-c"]),
        ("konsole", &["-e", "sh", "-c"]),
        ("xfce4-terminal", &["-e", "sh", "-c"]),
        ("mate-terminal", &["-e", "sh", "-c"]),
        ("alacritty", &["-e", "sh", "-c"]),
        ("kitty", &["sh", "-c"]),
        ("xterm", &["-e", "sh", "-c"]),
    ];

    for (term, args) in terminals {
        if find_in_path(term).is_some() {
            let status = Command::new(term).args(*args).arg(&elev).status().ok()?;
            return Some(status.success());
        }
    }
    None
}

fn run_package_install(mgr: PkgManager) -> Result<(), String> {
    let script = mgr.install_shell_cmd();
    eprintln!(
        "[NEGATIVE] Eksik paketler {} ile otomatik yukleniyor...\n[NEGATIVE] Installing required packages via {}...",
        mgr.label(),
        mgr.label()
    );
    notify(
        "NEGATIVE Browser",
        "Installing required Linux packages (GTK3 / WebKitGTK 4.1)...",
    );

    if is_root() {
        let status = Command::new("sh")
            .args(["-c", script])
            .status()
            .map_err(|e| format!("Failed to run installer shell: {e}"))?;
        return if status.success() {
            Ok(())
        } else {
            Err(format!("Package installation exited with status {status}."))
        };
    }

    if stdin_is_tty() {
        if find_in_path("sudo").is_some() {
            let status = Command::new("sudo")
                .args(["sh", "-c", script])
                .status()
                .map_err(|e| format!("Failed to run sudo: {e}"))?;
            return if status.success() {
                Ok(())
            } else {
                Err(format!("sudo installation exited with status {status}."))
            };
        }
        if find_in_path("doas").is_some() {
            let status = Command::new("doas")
                .args(["sh", "-c", script])
                .status()
                .map_err(|e| format!("Failed to run doas: {e}"))?;
            return if status.success() {
                Ok(())
            } else {
                Err(format!("doas installation exited with status {status}."))
            };
        }
    }

    if has_gui() && find_in_path("pkexec").is_some() {
        let status = Command::new("pkexec")
            .args(["sh", "-c", script])
            .status()
            .map_err(|e| format!("Failed to launch pkexec: {e}"))?;
        return if status.success() {
            Ok(())
        } else {
            Err(format!(
                "Graphical password prompt was cancelled or failed (status {status})."
            ))
        };
    }

    if has_gui() {
        if let Some(ok) = install_in_terminal(script) {
            return if ok {
                Ok(())
            } else {
                Err("Terminal package installation failed or was cancelled.".into())
            };
        }
    }

    Err(format!(
        "Could not elevate privileges automatically. Please run:\n  sudo sh -c '{}'",
        script.replace('\'', "'\"'\"'")
    ))
}

fn ensure_executable(path: &Path) {
    if let Ok(meta) = fs::metadata(path) {
        let mode = meta.permissions().mode();
        if mode & 0o111 == 0 {
            let mut perms = meta.permissions();
            perms.set_mode(mode | 0o755);
            let _ = fs::set_permissions(path, perms);
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let force_install = args.iter().any(|a| a == "--install-deps");
    let check_only = args.iter().any(|a| a == "--check-deps");

    let exe_path = match env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            show_error_dialog(&format!("NEGATIVE Browser: could not locate executable path: {e}"));
            std::process::exit(1);
        }
    };
    let dir = exe_path.parent().unwrap_or_else(|| Path::new("."));
    let target_bin = dir.join("negative-bin");

    if !target_bin.is_file() {
        show_error_dialog(&format!(
            "NEGATIVE Browser: missing '{}' next to '{}'.\n\nPlease extract the full archive into a folder and run './negative' from there.",
            target_bin.display(),
            exe_path.display()
        ));
        std::process::exit(1);
    }

    ensure_executable(&target_bin);

    let mut missing = missing_libraries(&target_bin);
    if check_only {
        if missing.is_empty() {
            println!("OK: all required Linux runtime libraries are installed.");
            std::process::exit(0);
        } else {
            println!("MISSING: {}", missing.join(", "));
            std::process::exit(2);
        }
    }

    if force_install || !missing.is_empty() {
        if !missing.is_empty() {
            eprintln!(
                "[NEGATIVE] Missing runtime libraries: {}",
                missing.join(", ")
            );
        }
        let Some(mgr) = detect_pkg_manager() else {
            show_error_dialog(&format!(
                "NEGATIVE Browser needs GTK3 and WebKitGTK 4.1, but no supported package manager was found.\n\nMissing libraries:\n{}\n\nPlease install webkit2gtk-4.1, gtk3, libsoup3, and curl using your distribution's package manager.",
                missing.join(", ")
            ));
            std::process::exit(1);
        };

        if let Err(err) = run_package_install(mgr) {
            show_error_dialog(&format!(
                "NEGATIVE Browser could not automatically install required packages.\n\n{}\n\nManual command:\n  sudo sh -c \"{}\"",
                err,
                mgr.install_shell_cmd()
            ));
            std::process::exit(1);
        }

        missing = missing_libraries(&target_bin);
        if !missing.is_empty() {
            show_error_dialog(&format!(
                "NEGATIVE Browser installed packages via {}, but some libraries are still missing:\n{}\n\nTry running:\n  sudo sh -c \"{}\"",
                mgr.label(),
                missing.join(", "),
                mgr.install_shell_cmd()
            ));
            std::process::exit(1);
        }

        if force_install {
            println!("[NEGATIVE] All required packages are installed.");
            return;
        }
    }

    // Prevent common WebKitGTK 2.42+ blank window / GBM crashes on Wayland, NVIDIA & VMs.
    if env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    let pass_args: Vec<String> = args
        .into_iter()
        .filter(|a| a != "--install-deps" && a != "--check-deps")
        .collect();

    let err = Command::new(&target_bin).args(&pass_args).exec();
    show_error_dialog(&format!(
        "NEGATIVE Browser failed to start '{}': {err}",
        target_bin.display()
    ));
    std::process::exit(1);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_missing_sonames_from_ldd() {
        let sample = "\
\tlinux-vdso.so.1 (0x00007ffe12340000)
\tlibwebkit2gtk-4.1.so.0 => not found
\tlibgtk-3.so.0 => /lib/x86_64-linux-gnu/libgtk-3.so.0 (0x00007f00)
\tlibjavascriptcoregtk-4.1.so.0 => not found
\tlibwebkit2gtk-4.1.so.0 => not found
\tlibc.so.6 => /lib/x86_64-linux-gnu/libc.so.6 (0x00007f11)
";
        let missing = parse_ldd_missing(sample);
        assert_eq!(
            missing,
            vec!["libwebkit2gtk-4.1.so.0", "libjavascriptcoregtk-4.1.so.0"]
        );
    }

    #[test]
    fn all_package_managers_include_webkit_and_gtk() {
        for mgr in [
            PkgManager::Apt,
            PkgManager::Dnf,
            PkgManager::Yum,
            PkgManager::Pacman,
            PkgManager::Zypper,
            PkgManager::Apk,
            PkgManager::Xbps,
            PkgManager::Emerge,
            PkgManager::Eopkg,
        ] {
            let cmd = mgr.install_shell_cmd();
            assert!(cmd.contains("webkit"), "{mgr:?} missing webkit");
            assert!(cmd.contains("gtk"), "{mgr:?} missing gtk");
        }
    }
}
