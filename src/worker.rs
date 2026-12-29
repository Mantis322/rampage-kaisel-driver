//! Klavye konuşmaları bu iş parçacığında olur; arayüz hiç beklemez.
use crate::hid::{self, Device, State};
use crate::lang::t;
use eframe::egui;
use hidapi::HidApi;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::{sync::Arc, thread, time::Duration};

pub enum Cmd {
    Apply(State),
    Backup,
    /// `true`: ilk yedek, `false`: Yedekle düğmesiyle alınan.
    Restore(bool),
    Profile(u8),
    Live(bool),
}

pub enum Msg {
    /// Uygulama istemeden klavyeden okunan durum (bağlantı, Fn kısayolu).
    Loaded(State),
    Done(State, &'static str),
    Failed(String),
    Disconnected(String),
    Depth(usize, u16),
}

pub struct Worker {
    pub tx: Option<Sender<Cmd>>,
    pub rx: Receiver<Msg>,
    thread: Option<thread::JoinHandle<()>>,
}

impl Worker {
    pub fn start(ctx: egui::Context) -> Self {
        let (tx, cmds) = channel();
        let (msgs, rx) = channel();
        let out = Out(msgs, ctx);
        let thread = Some(thread::spawn(move || run(cmds, out)));
        Self { tx: Some(tx), rx, thread }
    }

    pub fn send(&self, cmd: Cmd) {
        let _ = self.tx.as_ref().unwrap().send(cmd);
    }

    /// Yarım kalan yazma bitsin ve canlı akış kapansın diye beklenir.
    pub fn stop(&mut self) {
        self.tx = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[derive(Clone)]
struct Out(Sender<Msg>, egui::Context);

impl Out {
    fn send(&self, m: Msg) {
        let _ = self.0.send(m);
        self.1.request_repaint();
    }
}

fn connect(api: &mut HidApi) -> Result<(Device, State), String> {
    api.refresh_devices().map_err(|e| e.to_string())?;
    let dev = Device::open(api)?;
    let state = dev.read()?;
    Ok((dev, state))
}

fn run(cmds: Receiver<Cmd>, out: Out) {
    let mut api = match HidApi::new() {
        Ok(api) => api,
        Err(e) => return out.send(Msg::Disconnected(format!("{}: {e}", t("USB erişimi açılamadı", "USB access could not be opened")))),
    };
    loop {
        let (dev, mut state) = match connect(&mut api) {
            Ok(x) => x,
            Err(e) => {
                out.send(Msg::Disconnected(e));
                match cmds.recv_timeout(Duration::from_millis(1500)) {
                    Err(RecvTimeoutError::Disconnected) => return,
                    _ => continue,
                }
            }
        };
        out.send(Msg::Loaded(state.clone()));
        let live = Arc::new(AtomicBool::new(false));
        let quit = session(&api, &dev, &mut state, &cmds, &out, &live);
        live.store(false, Ordering::Relaxed);
        let _ = dev.set_live(false);
        if quit {
            return;
        }
    }
}

/// Bağlantı kopunca `false`, uygulama kapanınca `true` döner.
fn session(
    api: &HidApi,
    dev: &Device,
    state: &mut State,
    cmds: &Receiver<Cmd>,
    out: &Out,
    live: &Arc<AtomicBool>,
) -> bool {
    loop {
        let result = match cmds.recv_timeout(Duration::from_secs(2)) {
            Err(RecvTimeoutError::Disconnected) => return true,
            Err(RecvTimeoutError::Timeout) => {
                // Fn kısayoluyla değişen profil veya ışığı yakala.
                match dev.profile().and_then(|p| Ok((p, dev.light()?))) {
                    Err(_) => return false,
                    Ok(now) if now == (state.profile, state.light) => continue,
                    Ok(_) => match dev.read() {
                        Err(_) => return false,
                        Ok(s) => {
                            *state = s;
                            out.send(Msg::Loaded(state.clone()));
                            continue;
                        }
                    },
                }
            }
            Ok(Cmd::Live(on)) => {
                if let Err(e) = set_live(api, dev, on, live, out) {
                    out.send(Msg::Failed(e));
                }
                continue;
            }
            Ok(Cmd::Apply(s)) => dev.apply(&s).map(|s| (s, t("Ayarlar klavyeye yazıldı ve doğrulandı.", "Settings written to the keyboard and verified."))),
            Ok(Cmd::Backup) => dev.save_backup().map(|s| (s, t("Bu profil yedeklendi.", "This profile was backed up."))),
            Ok(Cmd::Restore(first)) => dev.restore(first).map(|s| (s, t("Yedeğe dönüldü.", "The backup was restored."))),
            Ok(Cmd::Profile(p)) => dev.set_profile(p).and_then(|_| dev.read()).map(|s| (s, t("Profil değişti.", "Profile changed."))),
        };
        match result {
            Ok((s, note)) => {
                *state = s;
                out.send(Msg::Done(state.clone(), note));
            }
            Err(e) => {
                out.send(Msg::Failed(e));
                // Yarım kalmış olabilir: ekranda klavyenin gerçek hali dursun.
                match dev.read() {
                    Ok(s) => {
                        *state = s;
                        out.send(Msg::Loaded(state.clone()));
                    }
                    Err(_) => return false,
                }
            }
        }
    }
}

fn set_live(api: &HidApi, dev: &Device, on: bool, live: &Arc<AtomicBool>, out: &Out) -> Result<(), String> {
    if on && !live.load(Ordering::Relaxed) {
        let input = hid::open_live(api)?;
        live.store(true, Ordering::Relaxed);
        let (live, out) = (live.clone(), out.clone());
        thread::spawn(move || {
            let mut buf = [0; 65];
            while live.load(Ordering::Relaxed) {
                match input.read_timeout(&mut buf, 100) {
                    Ok(n) => {
                        if let Some((slot, depth)) = hid::parse_live(&buf[..n]) {
                            out.send(Msg::Depth(slot, depth));
                        }
                    }
                    Err(_) => return,
                }
            }
        });
    }
    live.store(on, Ordering::Relaxed);
    dev.set_live(on)
}
