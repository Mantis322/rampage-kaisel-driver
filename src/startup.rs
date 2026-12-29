//! Bilgisayar açılınca başlama ve tek pencere.
use crate::lang::t;
use eframe::egui::{Context, ViewportCommand, ViewportId};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::{thread, time::Duration};

pub const MINIMIZED: &str = "--minimized";
/// Yalnızca bu bilgisayardan erişilir; iki Kaisel aynı anda klavyeyle konuşmasın diye.
const DOOR: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 47311);
const HELLO: &[u8; 6] = b"KAISEL";

#[cfg(not(windows))]
pub use mac::{enabled, first_run, save_language, saved_language, set};
#[cfg(windows)]
pub use win::{enabled, save_language, saved_language, set};

pub fn door() -> Option<TcpListener> {
    TcpListener::bind(DOOR).ok()
}

/// Kapıyı tutan gerçekten Kaisel ise onu öne getirir ve `true` döner.
pub fn show_other() -> bool {
    knock(DOOR).unwrap_or(false)
}

fn knock(addr: SocketAddr) -> std::io::Result<bool> {
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(500))?;
    s.set_read_timeout(Some(Duration::from_secs(2)))?;
    s.write_all(HELLO)?;
    greeted(&mut s)
}

fn greeted(s: &mut TcpStream) -> std::io::Result<bool> {
    let mut got = [0; 6];
    s.read_exact(&mut got)?;
    Ok(&got == HELLO)
}

pub fn answer(door: TcpListener, ctx: Context) {
    serve(door, move || {
        for cmd in [ViewportCommand::Minimized(false), ViewportCommand::Focus] {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, cmd);
        }
        ctx.request_repaint();
    });
}

fn serve(door: TcpListener, show: impl Fn() + Send + 'static) {
    thread::spawn(move || {
        for mut s in door.incoming().flatten() {
            let _ = s.set_read_timeout(Some(Duration::from_secs(1)));
            if greeted(&mut s).unwrap_or(false) {
                let _ = s.write_all(HELLO);
                show();
            }
        }
    });
}

#[cfg(windows)]
mod win {
    use super::t;
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    // packaging/windows.iss aynı değeri yazar.
    const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    /// Görev Yöneticisi'nden kapatılınca Windows buraya 03 ile başlayan bir değer koyar.
    const APPROVED: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";
    /// Kurulum sihirbazı da seçilen dili buraya yazar.
    const SETTINGS: &str = r"HKCU\Software\Kaisel";
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    fn reg(args: &[&str]) -> Option<String> {
        let out = Command::new("reg").args(args).creation_flags(CREATE_NO_WINDOW).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    pub fn saved_language() -> Option<String> {
        reg(&["query", SETTINGS, "/v", "Language"])?.split_whitespace().last().map(Into::into)
    }

    pub fn save_language(lang: &str) -> Option<()> {
        reg(&["add", SETTINGS, "/v", "Language", "/t", "REG_SZ", "/d", lang, "/f"]).map(|_| ())
    }

    pub fn enabled() -> bool {
        let blocked = || reg(&["query", APPROVED, "/v", "Kaisel"]).is_some_and(|s| s.contains("REG_BINARY    03"));
        reg(&["query", RUN, "/v", "Kaisel"]).is_some() && !blocked()
    }

    pub fn set(on: bool) -> Result<(), String> {
        let done = if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let line = format!("\"{}\" {}", exe.display(), super::MINIMIZED);
            reg(&["delete", APPROVED, "/v", "Kaisel", "/f"]);
            reg(&["add", RUN, "/v", "Kaisel", "/t", "REG_SZ", "/d", &line, "/f"])
        } else {
            reg(&["delete", RUN, "/v", "Kaisel", "/f"])
        };
        done.map(|_| ()).ok_or(t("Windows başlangıç ayarı değiştirilemedi.", "The Windows startup setting could not be changed.").into())
    }
}

/// Testlerde Windows'ta da derlenir; Mac'e özgü çağrı yoktur.
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
mod mac {
    use super::t;
    use std::{fs, path::PathBuf, process::Command};

    fn file() -> Option<PathBuf> {
        Some(std::env::home_dir()?.join("Library/LaunchAgents/local.kaisel.app.plist"))
    }

    fn defaults(args: &[&str]) -> Option<String> {
        let out = Command::new("defaults").args(args).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    }

    pub fn saved_language() -> Option<String> {
        defaults(&["read", "local.kaisel.app", "Language"])
    }

    pub fn save_language(lang: &str) -> Option<()> {
        defaults(&["write", "local.kaisel.app", "Language", lang]).map(|_| ())
    }

    pub fn enabled() -> bool {
        file().and_then(|f| fs::read_to_string(f).ok()).is_some_and(|s| s.contains("<true/>"))
    }

    /// Kapatınca dosya silinmez, `false` yazılır; yoksa sonraki açılış ilk açılış sanılır.
    pub fn set(on: bool) -> Result<(), String> {
        let fail = |e: std::io::Error| format!("{}: {e}", t("Açılışta başlama ayarı değiştirilemedi", "The startup setting could not be changed"));
        let file = file().ok_or(t("Kullanıcı klasörü bulunamadı.", "The home folder was not found."))?;
        let exe = std::env::current_exe().map_err(fail)?;
        fs::create_dir_all(file.parent().unwrap()).map_err(fail)?;
        fs::write(file, plist(&exe.to_string_lossy(), on)).map_err(fail)
    }

    /// Mac'te kurulum sihirbazı yok: Uygulamalar'dan ilk açılışta kendini ekler.
    pub fn first_run() {
        let installed = std::env::current_exe().is_ok_and(|e| e.to_string_lossy().contains("/Applications/"));
        if installed && file().is_some_and(|f| !f.exists()) {
            let _ = set(true);
        }
    }

    pub fn plist(exe: &str, on: bool) -> String {
        let exe = exe.replace('&', "&amp;").replace('<', "&lt;");
        format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>local.kaisel.app</string>
    <key>ProgramArguments</key><array><string>{exe}</string><string>{}</string></array>
    <key>RunAtLoad</key><{on}/>
</dict>
</plist>
"#,
            super::MINIMIZED
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn second_window_calls_the_first_one() {
        let door = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let addr = door.local_addr().unwrap();
        let (tx, shown) = std::sync::mpsc::channel();
        serve(door, move || tx.send(()).unwrap());
        // Başka bir program (örneğin tarayıcı) pencereyi öne getiremez.
        TcpStream::connect(addr).unwrap().write_all(b"GET / HTTP/1.1\r\n").unwrap();
        assert!(knock(addr).unwrap());
        shown.recv_timeout(Duration::from_secs(1)).unwrap();
        assert!(shown.try_recv().is_err());
    }

    #[test]
    fn mac_login_item_keeps_the_choice() {
        let on = mac::plist("/Applications/A & B.app/kaisel", true);
        assert!(on.contains("<string>/Applications/A &amp; B.app/kaisel</string><string>--minimized</string>"));
        assert!(on.contains("<key>RunAtLoad</key><true/>"));
        assert!(mac::plist("x", false).contains("<key>RunAtLoad</key><false/>"));
    }
}
