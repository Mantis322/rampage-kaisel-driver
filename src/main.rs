#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod hid;
mod lang;
mod layout;
mod macro_page;
mod macros;
mod startup;
mod worker;

use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use hid::{Key, Light, PICTURE_MODE, PICTURE_SLOT, RAPID_TRIGGER, SLOTS, State, UNITS_PER_MM};
use lang::t;
use layout::{KEYS, KeyCap};
use std::collections::BTreeSet;
use worker::{Cmd, Msg, Worker};

const YELLOW: Color32 = Color32::from_rgb(245, 197, 24);
const DESK: Color32 = Color32::from_rgb(20, 21, 23);
const CASE: Color32 = Color32::from_rgb(33, 35, 38);
const CAP: Color32 = Color32::from_rgb(66, 70, 76);
const CAP_DARK: Color32 = Color32::from_rgb(47, 50, 55);
const INK: Color32 = Color32::from_rgb(236, 237, 238);
const MUTED: Color32 = Color32::from_rgb(166, 171, 178);
const RED: Color32 = Color32::from_rgb(255, 128, 112);
const TRAVEL_MM: f32 = 4.0; // göstergenin ölçeği

const RAINBOW: u8 = 7;
const SOLID: u8 = 8;
/// Fn kısayolu renk yerine bu hazır renklerin sırasını yazar.
const PRESETS: [[u8; 3]; 7] =
    [[255, 0, 0], [0, 255, 0], [0, 0, 255], [255, 88, 0], [119, 0, 255], [255, 255, 0], [255, 255, 255]];

/// Türkçe ve İngilizce adı.
type Name = (&'static str, &'static str);
#[rustfmt::skip]
const EFFECTS: &[(u8, Name, &[Name])] = &[
    (0, ("Kapalı", "Off"), &[]), (1, ("Sabit renk", "Solid color"), &[]),
    (PICTURE_MODE, ("Tuş tuş renk", "Color per key"), &[]), (2, ("Nefes", "Breathing"), &[]),
    (3, ("Neon", "Neon"), &[]),
    (4, ("Dalga", "Wave"), &[RIGHT, LEFT, ("Aşağı", "Down"), ("Yukarı", "Up")]), (5, ("Halka", "Ripple"), &[]),
    (6, ("Yağmur damlası", "Raindrops"), &[]), (7, ("Yılan", "Snake"), &[("Zikzak", "Zigzag"), ("Döngü", "Loop")]),
    (8, ("Basınca yan", "Light on press"), &[]), (19, ("Basınca sön", "Dim on press"), &[]),
    (9, ("Birleşme", "Converge"), &[]), (10, ("Sinüs dalgası", "Sine wave"), &[]),
    (11, ("Kaleydoskop", "Kaleidoscope"), &[("Dışa", "Outward"), ("İçe", "Inward")]),
    (12, ("Çizgi dalga", "Line wave"), &[]), (14, ("Lazer", "Laser"), &[]),
    (15, ("Dairesel dalga", "Circular wave"), &[("Sola dönen", "Turning left"), ("Sağa dönen", "Turning right")]),
    (16, ("Gökkuşağı", "Rainbow"), &[]), (17, ("Yağmur", "Rain"), &[]), (18, ("Meteor", "Meteor"), &[]),
    (23, ("Tren", "Train"), &[]), (24, ("Havai fişek", "Fireworks"), &[RIGHT, LEFT]),
];
const RIGHT: Name = ("Sağa", "Right");
const LEFT: Name = ("Sola", "Left");

const GROUPS: &[(Name, &[usize])] = &[
    (("WASD", "WASD"), &[14, 9, 15, 21]),
    (("Oklar", "Arrows"), &[82, 77, 83, 89]),
    (("Sayılar", "Numbers"), &[7, 13, 19, 25, 31, 37, 43, 49, 55, 61]),
];

#[derive(PartialEq, Clone, Copy)]
enum Tab {
    Keys,
    Light,
    Macro,
}

struct App {
    worker: Worker,
    base: Option<State>,
    draft: Option<State>,
    offline: String,
    note: Option<(String, bool)>,
    busy: bool,
    tab: Tab,
    selected: BTreeSet<usize>,
    live: bool,
    depth: [u16; SLOTS],
    last_pressed: Option<usize>,
    drag_from: Option<Pos2>,
    confirm_restore: bool,
    macro_slot: usize,
    macro_mode: u8,
    same_delay: u16,
    recording: Option<macros::Recording>,
    paint: [u8; 3],
    autostart: bool,
    minimize: bool,
}

fn main() -> eframe::Result {
    let door = startup::door();
    if door.is_none() && startup::show_other() {
        return Ok(());
    }
    lang::load();
    #[cfg(target_os = "macos")]
    startup::first_run();
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../packaging/kaisel.png")).unwrap();
    let mut options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120.0, 780.0])
            .with_min_inner_size([980.0, 720.0])
            .with_icon(icon),
        ..Default::default()
    };
    // AMD'nin OpenGL sürücüsü kapanışta çökebiliyor; DirectX, Vulkan ve Metal yeter.
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends.remove(eframe::wgpu::Backends::GL);
    }
    let run = move |cc: &eframe::CreationContext<'_>| {
        if let Some(door) = door {
            startup::answer(door, cc.egui_ctx.clone());
        }
        Ok(Box::new(App::new(&cc.egui_ctx)) as Box<dyn eframe::App>)
    };
    eframe::run_native("Kaisel", options, Box::new(run))
}

fn style(ctx: &egui::Context) {
    // Windows ile gelen Bahnschrift; yoksa egui'nin kendi yazı tipi kalır.
    if let Ok(bytes) = std::fs::read("C:/Windows/Fonts/bahnschrift.ttf") {
        let mut fonts = egui::FontDefinitions::default();
        fonts.font_data.insert("ui".into(), egui::FontData::from_owned(bytes).into());
        fonts.families.get_mut(&egui::FontFamily::Proportional).unwrap().insert(0, "ui".into());
        ctx.set_fonts(fonts);
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|s| {
        for (kind, size) in [
            (egui::TextStyle::Body, 15.0),
            (egui::TextStyle::Button, 15.0),
            (egui::TextStyle::Small, 13.0),
            (egui::TextStyle::Heading, 22.0),
        ] {
            s.text_styles.insert(kind, egui::FontId::proportional(size));
        }
        s.spacing.item_spacing = vec2(8.0, 8.0);
        s.spacing.button_padding = vec2(12.0, 6.0);
        s.spacing.interact_size.y = 30.0;
        s.spacing.slider_width = 300.0;
        s.spacing.icon_width = 20.0;
        s.spacing.icon_width_inner = 12.0;
        let v = &mut s.visuals;
        v.panel_fill = DESK;
        v.window_fill = CASE;
        v.extreme_bg_color = Color32::from_rgb(12, 13, 14);
        v.override_text_color = None;
        v.selection.bg_fill = YELLOW;
        v.selection.stroke = Stroke::new(1.0, DESK);
        v.slider_trailing_fill = true;
        for (w, fill) in [
            (&mut v.widgets.inactive, CAP_DARK),
            (&mut v.widgets.hovered, CAP),
            (&mut v.widgets.active, CAP),
            (&mut v.widgets.open, CAP),
        ] {
            w.bg_fill = fill;
            w.weak_bg_fill = fill;
            w.fg_stroke = Stroke::new(2.0, INK);
            w.corner_radius = CornerRadius::same(6);
            w.bg_stroke = Stroke::new(1.0, Color32::from_rgb(98, 103, 110));
        }
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
    });
}

/// 400 -> "2,00", İngilizcede "2.00"
fn mm(units: u16) -> String {
    decimal(mm_f(units).into())
}

fn decimal(v: f64) -> String {
    format!("{v:.2}").replace('.', t(",", "."))
}

fn rgb([r, g, b]: [u8; 3]) -> Color32 {
    Color32::from_rgb(r, g, b)
}

fn text_on(c: Color32) -> Color32 {
    let light = 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
    if light > 140.0 { DESK } else { INK }
}

fn light_color(l: &Light) -> [u8; 3] {
    PRESETS.get((l.option & 15) as usize).copied().unwrap_or(l.rgb)
}

/// Bırakma noktası basma noktasından derin olamaz; eşitse birlikte hareket eder.
fn set_press(k: &mut Key, press: u16) {
    if k.lift == k.press || k.lift > press {
        k.lift = press;
    }
    k.press = press;
}

fn make_light(old: Light, mode: u8, direction: u8, rainbow: bool, color: [u8; 3]) -> Light {
    if mode == PICTURE_MODE {
        // Bu kipte seçenek alanı desen yuvasını taşır.
        return Light { mode, option: PICTURE_SLOT << 4, rgb: [0, 200, 200], ..old };
    }
    Light { mode, option: direction << 4 | if rainbow { RAINBOW } else { SOLID }, rgb: color, ..old }
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        style(ctx);
        Self {
            worker: Worker::start(ctx.clone()),
            base: None,
            draft: None,
            offline: t("Klavye aranıyor…", "Looking for the keyboard…").into(),
            note: None,
            busy: false,
            tab: Tab::Keys,
            selected: BTreeSet::new(),
            live: false,
            depth: [0; SLOTS],
            last_pressed: None,
            drag_from: None,
            confirm_restore: false,
            macro_slot: 0,
            macro_mode: 0,
            same_delay: 30,
            recording: None,
            paint: [245, 197, 24],
            autostart: startup::enabled(),
            minimize: std::env::args().any(|a| a == startup::MINIMIZED),
        }
    }

    fn receive(&mut self) {
        while let Ok(msg) = self.worker.rx.try_recv() {
            match msg {
                Msg::Loaded(s) => {
                    let keep = match (&self.base, &mut self.draft) {
                        (Some(b), Some(d)) if b.profile == s.profile => {
                            if d.light == b.light {
                                d.light = s.light;
                            }
                            true
                        }
                        _ => false,
                    };
                    if !keep {
                        self.draft = Some(s.clone());
                        self.live = false;
                    }
                    self.base = Some(s);
                    self.busy = false;
                }
                Msg::Done(s, note) => {
                    self.draft = Some(s.clone());
                    self.base = Some(s);
                    self.note = Some((note.into(), true));
                    self.busy = false;
                }
                Msg::Failed(e) => {
                    if std::mem::take(&mut self.live) {
                        self.worker.send(Cmd::Live(false));
                    }
                    self.note = Some((e, false));
                    self.busy = false;
                }
                Msg::Disconnected(e) => {
                    self.offline = e;
                    (self.base, self.draft, self.recording) = (None, None, None);
                    (self.busy, self.live, self.confirm_restore) = (false, false, false);
                    self.depth = [0; SLOTS];
                }
                Msg::Depth(slot, d) => {
                    self.depth[slot] = d;
                    self.last_pressed = Some(slot);
                }
            }
        }
    }

    fn command(&mut self, cmd: Cmd) {
        (self.busy, self.note) = (true, None);
        self.worker.send(cmd);
    }

    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            // Kayıt sürerken başka yere geçilmesin.
            if self.recording.is_some() {
                ui.disable();
            }
            ui.label(RichText::new("Kaisel").heading().strong());
            ui.add_space(16.0);
            ui.selectable_value(&mut self.tab, Tab::Keys, t("Tuşlar", "Keys"));
            ui.selectable_value(&mut self.tab, Tab::Light, t("Işık", "Lighting"));
            ui.selectable_value(&mut self.tab, Tab::Macro, t("Makro", "Macros"));
            let (Some(base), Some(draft)) = (&self.base, &self.draft) else { return };
            let (dirty, active, target) = (base != draft, base.profile, draft.clone());
            ui.add_space(16.0);
            ui.label(RichText::new(t("Profil", "Profile")).color(MUTED));
            for p in 0..3 {
                let b = ui
                    .add_enabled(!dirty && !self.busy, egui::Button::selectable(p == active, (p + 1).to_string()))
                    .on_disabled_hover_text(t("Önce değişiklikleri uygula veya vazgeç.", "Apply or discard your changes first."));
                if b.clicked() && p != active {
                    self.command(Cmd::Profile(p));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let ready = dirty && !self.busy;
                let label = RichText::new(t("Uygula", "Apply")).strong().color(if ready { DESK } else { MUTED });
                let fill = if ready { YELLOW } else { CAP_DARK };
                if ui.add_enabled(ready, egui::Button::new(label).fill(fill)).clicked() {
                    self.command(Cmd::Apply(target));
                }
                if ui.add_enabled(ready, egui::Button::new(t("Vazgeç", "Discard"))).clicked() {
                    self.draft = self.base.clone();
                }
                let b = ui
                    .add_enabled(has_backup(active, true) && !self.busy, egui::Button::new(t("Yedeğe dön", "Restore backup")))
                    .on_disabled_hover_text(t("Yedek, bu profile ilk kez yazarken alınır.", "A backup is made the first time this profile is written."));
                if b.clicked() {
                    self.confirm_restore = true;
                }
                let b = ui
                    .add_enabled(!dirty && !self.busy, egui::Button::new(t("Yedekle", "Back up")))
                    .on_hover_text(t(
                        "Bu profilin klavyedeki ayarlarını ve makroları saklar. Yedekle ile aldığın önceki yedeğin yerine geçer.",
                        "Saves this profile's settings and the macros as they are on the keyboard. Replaces the last backup you made here.",
                    ))
                    .on_disabled_hover_text(t("Önce değişiklikleri uygula veya vazgeç.", "Apply or discard your changes first."));
                if b.clicked() {
                    self.command(Cmd::Backup);
                }
                if self.busy {
                    ui.spinner();
                }
            });
        });
    }

    fn footer(&mut self, ui: &mut Ui) {
        let (text, color) = match (&self.note, &self.base, &self.draft) {
            (_, None, _) => (self.offline.clone(), RED),
            _ if self.busy => (t("Klavyeyle konuşuluyor. Kabloyu çıkarma.", "Talking to the keyboard. Do not unplug it.").into(), INK),
            (_, Some(b), Some(d)) if b != d => {
                let what = changes(b, d);
                let error = self.note.iter().find(|n| !n.1).map(|n| format!("{} ", n.0));
                let color = if error.is_some() { RED } else { YELLOW };
                let pending = t("henüz klavyeye yazılmadı.", "not written to the keyboard yet.");
                (format!("{}{what} {}, {pending}", error.unwrap_or_default(), t("değişti", "changed")), color)
            }
            (Some((t, ok)), ..) => (t.clone(), if *ok { INK } else { RED }),
            _ => (t("Klavye bağlı.", "Keyboard connected.").into(), MUTED),
        };
        ui.horizontal(|ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                for (name, english) in [("English", true), ("Türkçe", false)] {
                    let current = lang::english() == english;
                    if ui.selectable_label(current, name).clicked() && !current {
                        // Eski dilde kalmış bildirim silinir.
                        self.note = lang::choose(english).err().map(|e| (e, false));
                    }
                }
                ui.add_space(8.0);
                let r = ui
                    .checkbox(&mut self.autostart, t("Bilgisayar açılınca başlat", "Start with the computer"))
                    .on_hover_text(t("Kaisel oturum açılınca simge durumunda başlar.", "Kaisel starts minimized when you sign in."));
                if r.changed()
                    && let Err(e) = startup::set(self.autostart)
                {
                    self.note = Some((e, false));
                    self.autostart = startup::enabled();
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(text).color(color)).wrap());
                });
            });
        });
    }

    fn keyboard(&mut self, ui: &mut Ui) {
        let before = self.selected.clone();
        let Some(draft) = &self.draft else { return };
        let pad = 14.0;
        let unit = ((ui.available_width() - 2.0 * pad) / 16.0).min(68.0);
        let size = vec2(16.0 * unit + 2.0 * pad, 5.0 * unit + 2.0 * pad);
        let left = (ui.available_width() - size.x) / 2.0;
        let area = ui.allocate_space(vec2(ui.available_width(), size.y)).1;
        let case = Rect::from_min_size(area.min + vec2(left, 0.0), size);
        let board = ui.interact(case, ui.scope_id().with("board"), Sense::click_and_drag());
        ui.painter().rect_filled(case, 14.0, CASE);

        let add = ui.input(|i| i.modifiers.command || i.modifiers.shift);
        if board.clicked() && !add {
            self.selected.clear();
        }
        if board.drag_started() {
            self.drag_from = ui.input(|i| i.pointer.press_origin());
            if !add {
                self.selected.clear();
            }
        }
        let marquee = match (self.drag_from, ui.input(|i| i.pointer.latest_pos())) {
            (Some(a), Some(b)) => Some(Rect::from_two_pos(a, b)),
            _ => None,
        };

        for k in KEYS {
            let min = case.min + vec2(pad + k.x * unit, pad + k.y * unit);
            let rect = Rect::from_min_size(min, vec2(k.w, k.h) * unit).shrink(2.5);
            let r = ui.interact(rect, ui.scope_id().with(k.slot), Sense::click());
            let on = self.selected.contains(&k.slot);
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, k.name()));
            if r.clicked() {
                if !add {
                    let only = on && self.selected.len() == 1;
                    self.selected.clear();
                    if !only {
                        self.selected.insert(k.slot);
                    }
                } else if !self.selected.remove(&k.slot) {
                    self.selected.insert(k.slot);
                }
            }
            if marquee.is_some_and(|m| m.intersects(rect)) {
                self.selected.insert(k.slot);
            }
            let on = self.selected.contains(&k.slot);
            let edge = r.hovered() || r.has_focus();
            match self.tab {
                Tab::Keys => draw_key(ui, rect, k, &draft.keys[k.slot], on, edge, self.live.then_some(self.depth[k.slot])),
                Tab::Light => draw_lit(ui, rect, k, draft, on, edge),
                Tab::Macro => macro_page::draw_bind(ui, rect, k, &draft.binds[k.slot], on, edge),
            }
        }
        if let Some(m) = marquee {
            ui.painter().rect_stroke(m, 2.0, Stroke::new(1.0, YELLOW), StrokeKind::Inside);
        }
        if board.drag_stopped() || !ui.input(|i| i.pointer.primary_down()) {
            self.drag_from = None;
        }
        if self.selected != before {
            self.show_bound_macro();
        }
    }

    fn selection_bar(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            if ui.button(t("Tümü", "All")).clicked() {
                self.selected = KEYS.iter().map(|k| k.slot).collect();
            }
            for (name, slots) in GROUPS {
                if ui.button(t(name.0, name.1)).clicked() {
                    self.selected = slots.iter().copied().collect();
                }
            }
            if ui.add_enabled(!self.selected.is_empty(), egui::Button::new(t("Seçimi kaldır", "Clear selection"))).clicked() {
                self.selected.clear();
            }
            ui.add_space(8.0);
            let text = match self.selected.len() {
                0 => t(
                    "Ayarlamak için tuş seç. Sürükleyerek veya Ctrl ile birden fazla seçebilirsin.",
                    "Pick a key to set it up. Drag or hold Ctrl to pick several.",
                )
                .into(),
                1 => {
                    let slot = self.selected.first().unwrap();
                    format!("{} {}", KEYS.iter().find(|k| k.slot == *slot).unwrap().name(), t("seçili", "selected"))
                }
                n => format!("{n} {}", t("tuş seçili", "keys selected")),
            };
            ui.label(RichText::new(text).color(MUTED));
            if self.tab == Tab::Keys {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let r = ui
                        .add_enabled(!self.busy, egui::Checkbox::new(&mut self.live, t("Canlı test", "Live test")))
                        .on_hover_text(t(
                            "Tuşlara bastıkça derinliği gösterir. Açıkken bu pencereye yazı yazılmaz.",
                            "Shows the depth as you press keys. While it is on, you cannot type in this window.",
                        ));
                    if r.changed() {
                        self.depth = [0; SLOTS];
                        self.last_pressed = None;
                        self.worker.send(Cmd::Live(self.live));
                    }
                });
            }
        });
    }

    fn key_panel(&mut self, ui: &mut Ui) {
        let Some(draft) = &mut self.draft else { return };
        let sel: Vec<usize> = self.selected.iter().copied().collect();
        let shown = self.last_pressed.filter(|_| self.live).or(sel.first().copied()).unwrap_or(KEYS[0].slot);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(640.0);
                ui.add_enabled_ui(!sel.is_empty() && !self.busy, |ui| {
                    let first = draft.keys[sel.first().copied().unwrap_or(KEYS[0].slot)];
                    let mixed = |f: fn(&Key) -> u16| sel.iter().any(|s| f(&draft.keys[*s]) != f(&first));
                    let press = depth_row(ui, t("Basma noktası", "Press point"), first.press, 0.1..=3.4, mixed(|k| k.press));
                    let lift = depth_row(ui, t("Bırakma noktası", "Release point"), first.lift, 0.1..=mm_f(first.press), mixed(|k| k.lift));
                    let dead = depth_row(ui, t("Alt ölü bölge", "Bottom dead zone"), first.dead, 0.0..=1.0, mixed(|k| k.dead));
                    ui.add_space(6.0);
                    let mut rapid = first.rapid();
                    let label = if mixed(|k| k.rapid() as u16) { t("Rapid Trigger (karışık)", "Rapid Trigger (mixed)") } else { "Rapid Trigger" };
                    let rapid_changed = ui
                        .checkbox(&mut rapid, label)
                        .on_hover_text(t(
                            "Tuş, sabit noktayı beklemeden yön değiştirince basılır veya bırakılır.",
                            "The key presses or releases as soon as it changes direction, without waiting for a fixed point.",
                        ))
                        .changed();
                    let (rt_press, rt_lift) = ui
                        .add_enabled_ui(rapid, |ui| {
                            (
                                depth_row(ui, t("Basış hassasiyeti", "Press sensitivity"), first.rt_press, 0.01..=2.0, mixed(|k| k.rt_press)),
                                depth_row(ui, t("Bırakış hassasiyeti", "Release sensitivity"), first.rt_lift, 0.01..=2.0, mixed(|k| k.rt_lift)),
                            )
                        })
                        .inner;
                    for s in &sel {
                        let k = &mut draft.keys[*s];
                        if let Some(v) = press {
                            set_press(k, v);
                        }
                        if let Some(v) = lift {
                            k.lift = v.min(k.press);
                        }
                        k.dead = dead.unwrap_or(k.dead);
                        k.rt_press = rt_press.unwrap_or(k.rt_press);
                        k.rt_lift = rt_lift.unwrap_or(k.rt_lift);
                        if rapid_changed {
                            k.mode = k.mode & !RAPID_TRIGGER | if rapid { RAPID_TRIGGER } else { 0 };
                        }
                    }
                });
            });
            let label = KEYS.iter().find(|k| k.slot == shown).unwrap().name();
            gauge(ui, label, &draft.keys[shown], self.live.then_some(self.depth[shown]));
        });
    }

    fn light_panel(&mut self, ui: &mut Ui) {
        let Some(draft) = &mut self.draft else { return };
        let old = draft.light;
        let (mut mode, mut direction, mut rainbow) = (old.mode, old.option >> 4, old.option & 15 == RAINBOW);
        let (mut color, mut brightness, mut speed) = (light_color(&old), old.brightness.min(4), 4 - old.slowness.min(4));
        let effect = EFFECTS.iter().find(|e| e.0 == mode);
        ui.add_enabled_ui(!self.busy, |ui| {
            ui.horizontal(|ui| {
                row_name(ui, t("Efekt", "Effect"));
                egui::ComboBox::from_id_salt("effect")
                    .width(220.0)
                    .height(420.0)
                    .selected_text(effect.map_or(t("Bilinmeyen efekt", "Unknown effect"), |e| t(e.1.0, e.1.1)))
                    .show_ui(ui, |ui| {
                        for (id, name, _) in EFFECTS {
                            ui.selectable_value(&mut mode, *id, t(name.0, name.1));
                        }
                    });
            });
            if mode != old.mode {
                direction = 0;
                if old.mode == PICTURE_MODE {
                    rainbow = false;
                }
            }
            if mode != 0 {
                ui.horizontal(|ui| {
                    row_name(ui, t("Parlaklık", "Brightness"));
                    ui.add(egui::Slider::new(&mut brightness, 0..=4));
                });
            }
            if mode == PICTURE_MODE {
                ui.horizontal(|ui| {
                    row_name(ui, t("Tuş rengi", "Key color"));
                    let picked = ui.color_edit_button_srgb(&mut self.paint).changed();
                    let some = !self.selected.is_empty();
                    let paint = ui.add_enabled(some, egui::Button::new(t("Seçili tuşları boya", "Color selected keys"))).clicked();
                    if paint || picked {
                        for s in &self.selected {
                            draft.picture[*s] = self.paint;
                        }
                    }
                    if ui.add_enabled(some, egui::Button::new(t("Seçilenleri söndür", "Turn selected keys off"))).clicked() {
                        for s in &self.selected {
                            draft.picture[*s] = [0; 3];
                        }
                    }
                });
            } else if mode != 0 {
                if mode != 1 {
                    ui.horizontal(|ui| {
                        row_name(ui, t("Hız", "Speed"));
                        ui.add(egui::Slider::new(&mut speed, 0..=4));
                    });
                }
                ui.horizontal(|ui| {
                    row_name(ui, t("Renk", "Color"));
                    ui.add_enabled_ui(!rainbow, |ui| ui.color_edit_button_srgb(&mut color));
                    ui.checkbox(&mut rainbow, t("Çok renkli", "Multicolor"));
                });
                let directions = EFFECTS.iter().find(|e| e.0 == mode).map_or(&[][..], |e| e.2);
                if !directions.is_empty() {
                    ui.horizontal(|ui| {
                        row_name(ui, t("Yön", "Direction"));
                        for (i, name) in directions.iter().enumerate() {
                            ui.selectable_value(&mut direction, i as u8, t(name.0, name.1));
                        }
                    });
                }
            }
        });
        // Dokunulmayan ayar klavyedeki ham haliyle kalsın.
        if (mode, direction, rainbow, color) != (old.mode, old.option >> 4, old.option & 15 == RAINBOW, light_color(&old)) {
            draft.light = make_light(old, mode, direction, rainbow, color);
        }
        if brightness != old.brightness.min(4) {
            draft.light.brightness = brightness;
        }
        if speed != 4 - old.slowness.min(4) {
            draft.light.slowness = 4 - speed;
        }
    }

    fn restore_dialog(&mut self, ctx: &egui::Context) {
        if !self.confirm_restore {
            return;
        }
        let modal = egui::Modal::new(egui::Id::unique("restore")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(t("Yedeğe dönülsün mü?", "Restore the backup?"));
            ui.label(t(
                "Bu profildeki tuş ayarları, atamalar ve ışıklar yedekteki hâline döner. Makrolar üç profilde ortaktır, onlar da döner. Şimdiki ayarlar silinir.",
                "The keys, assignments and lighting of this profile go back to the backup. Macros are shared by all three profiles and go back too. The current settings are lost.",
            ));
            let mine = has_backup(self.base.as_ref().map_or(0, |b| b.profile), false);
            ui.horizontal(|ui| {
                for (show, first, name, hint) in [
                    (mine, false, t("Yedeğime dön", "Restore my backup"), t("Yedekle düğmesiyle aldığın son yedek", "The last backup you made with Back up")),
                    (true, true, t("İlk hâle dön", "Restore the original"), t("Uygulama bu profile ilk kez yazmadan önceki ayarlar", "The settings from before the app first wrote to this profile")),
                ] {
                    if show && ui.button(name).on_hover_text(hint).clicked() {
                        self.confirm_restore = false;
                        self.command(Cmd::Restore(first));
                    }
                }
                if ui.button(t("Vazgeç", "Cancel")).clicked() {
                    self.confirm_restore = false;
                }
            });
        });
        if modal.should_close() {
            self.confirm_restore = false;
        }
    }
}

fn has_backup(profile: u8, first: bool) -> bool {
    hid::backup_path(profile, first).is_ok_and(|p| p.exists())
}

/// "3 tuş, ışık ayarı ve 1 makro"
fn changes(b: &State, d: &State) -> String {
    let count = |n: usize, one: &str, many: &str| (n > 0).then(|| format!("{n} {}", if n == 1 { one } else { many }));
    let keys = KEYS.iter().filter(|k| b.keys[k.slot] != d.keys[k.slot] || b.binds[k.slot] != d.binds[k.slot]).count();
    let macros = b.macros.iter().zip(&d.macros).filter(|(b, d)| b != d).count();
    let light = (b.light != d.light || b.picture != d.picture)
        .then(|| if keys == 0 { t("Işık ayarı", "Lighting") } else { t("ışık ayarı", "the lighting") }.to_string());
    let parts = [count(keys, t("tuş", "key"), t("tuş", "keys")), light, count(macros, t("makro", "macro"), t("makro", "macros"))];
    let mut parts: Vec<String> = parts.into_iter().flatten().collect();
    let last = parts.pop().unwrap_or_default();
    if parts.is_empty() { last } else { format!("{} {} {last}", parts.join(", "), t("ve", "and")) }
}

fn mm_f(units: u16) -> f32 {
    units as f32 / UNITS_PER_MM
}

fn row_name(ui: &mut Ui, name: &str) -> egui::Response {
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    ui.allocate_ui_with_layout(vec2(150.0, 30.0), layout, |ui| {
        ui.set_min_width(150.0);
        ui.label(name)
    })
    .inner
}

/// Kullanıcı değiştirdiyse yeni değeri döndürür.
fn depth_row(ui: &mut Ui, name: &str, units: u16, range: std::ops::RangeInclusive<f32>, mixed: bool) -> Option<u16> {
    let mut v = mm_f(units);
    ui.horizontal(|ui| {
        let label = row_name(ui, name);
        let slider = egui::Slider::new(&mut v, range)
            .step_by(0.01)
            .suffix(" mm")
            .custom_formatter(|v, _| decimal(v))
            .custom_parser(|s| s.trim().trim_end_matches("mm").trim().replace(',', ".").parse().ok());
        let changed = ui.add(slider).labelled_by(label.id).changed();
        if mixed {
            ui.label(RichText::new(t("karışık", "mixed")).color(MUTED));
        }
        changed.then(|| (v * UNITS_PER_MM).round() as u16)
    })
    .inner
}

fn cap_color(k: &KeyCap) -> Color32 {
    if k.w > 1.0 && k.slot != 41 || k.x >= 15.0 || matches!(k.slot, 59 | 65 | 71 | 77 | 82 | 83) { CAP_DARK } else { CAP }
}

fn cap(ui: &Ui, rect: Rect, k: &KeyCap, fill: Color32, on: bool, hover: bool) {
    let p = ui.painter();
    p.rect_filled(rect, 6.0, fill);
    if k.slot == 81 {
        // ISO Enter'ın üst sırada sola taşan parçası
        let ear = Rect::from_min_size(rect.min - vec2(rect.width() * 0.21, 0.0), vec2(rect.width() * 0.5, rect.height() * 0.48));
        p.rect_filled(ear, 6.0, fill);
    }
    if on || hover {
        let stroke = if on { Stroke::new(2.0, YELLOW) } else { Stroke::new(1.0, MUTED) };
        p.rect_stroke(rect, 6.0, stroke, StrokeKind::Outside);
    }
}

fn draw_key(ui: &Ui, rect: Rect, k: &KeyCap, key: &Key, on: bool, hover: bool, depth: Option<u16>) {
    let fill = if on { YELLOW } else { cap_color(k) };
    cap(ui, rect, k, fill, on, hover);
    let p = ui.painter().with_clip_rect(rect);
    let (mut ink, mut sub) = if on { (DESK, DESK) } else { (INK, MUTED) };
    if let Some(d) = depth {
        let at = |units: u16| rect.top() + rect.height() * (mm_f(units) / TRAVEL_MM).min(1.0);
        if d > 0 {
            let reached = d >= key.press;
            let c = if reached { Color32::WHITE } else { Color32::from_gray(130) };
            p.rect_filled(Rect::from_min_max(rect.min, pos2(rect.right(), at(d))), 6.0, c);
            (ink, sub) = if reached { (DESK, DESK) } else { (ink, ink) };
        }
        p.hline(rect.x_range(), at(key.press), Stroke::new(1.0, if on { DESK } else { YELLOW }));
    }
    p.text(rect.min + vec2(8.0, 6.0), egui::Align2::LEFT_TOP, k.name(), egui::FontId::proportional(15.0), ink);
    let value = mm(depth.filter(|d| *d > 0).unwrap_or(key.press));
    p.text(rect.left_bottom() + vec2(8.0, -6.0), egui::Align2::LEFT_BOTTOM, value, egui::FontId::proportional(13.0), sub);
    if key.rapid() {
        p.text(rect.right_bottom() - vec2(6.0, 6.0), egui::Align2::RIGHT_BOTTOM, "RT", egui::FontId::proportional(11.0), if on { DESK } else { YELLOW });
    }
}

fn draw_lit(ui: &Ui, rect: Rect, k: &KeyCap, s: &State, on: bool, hover: bool) {
    let l = &s.light;
    let mut fill = cap_color(k);
    if l.mode == PICTURE_MODE && s.picture[k.slot] != [0; 3] {
        fill = rgb(s.picture[k.slot]);
    }
    cap(ui, rect, k, fill, on, hover);
    if l.mode != 0 && l.mode != PICTURE_MODE {
        let c = if l.option & 15 == RAINBOW {
            egui::ecolor::Hsva::new(k.x / 16.0, 0.75, 0.9, 1.0).into()
        } else {
            rgb(light_color(l))
        };
        let strip = Rect::from_min_max(pos2(rect.left() + 8.0, rect.bottom() - 13.0), rect.max - vec2(8.0, 8.0));
        ui.painter().rect_filled(strip, 2.0, c);
    }
    ui.painter().text(rect.min + vec2(8.0, 6.0), egui::Align2::LEFT_TOP, k.name(), egui::FontId::proportional(15.0), text_on(fill));
}

/// Tuş yolunun yandan görünüşü: çizgiler ayarlar, dolgu anlık derinlik.
fn gauge(ui: &mut Ui, label: &str, key: &Key, depth: Option<u16>) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(330.0, 236.0), Sense::hover());
    let p = ui.painter();
    let font = egui::FontId::proportional(13.0);
    let track = Rect::from_min_size(rect.min + vec2(110.0, 26.0), vec2(46.0, 200.0));
    let y = |units: u16| track.top() + track.height() * (mm_f(units) / TRAVEL_MM).min(1.0);
    p.text(pos2(track.center().x, rect.top()), egui::Align2::CENTER_TOP, label, egui::FontId::proportional(16.0), INK);
    p.rect_filled(track, 4.0, CASE);
    for i in 0..=4 {
        let at = y(i * UNITS_PER_MM as u16);
        p.hline(track.left() - 8.0..=track.left(), at, Stroke::new(1.0, MUTED));
        p.text(pos2(track.left() - 14.0, at), egui::Align2::RIGHT_CENTER, format!("{i} mm"), font.clone(), MUTED);
    }
    if let Some(d) = depth {
        let c = if d >= key.press { YELLOW } else { CAP };
        p.rect_filled(Rect::from_min_max(track.min, pos2(track.right(), y(d))), 4.0, c);
        p.text(pos2(rect.left(), rect.top()), egui::Align2::LEFT_TOP, format!("{} mm", mm(d)), egui::FontId::proportional(20.0), INK);
    }
    let line = |units: u16, text: String, offset: f32| {
        p.hline(track.left()..=track.right() + 10.0, y(units), Stroke::new(2.0, YELLOW));
        p.text(pos2(track.right() + 16.0, y(units) + offset), egui::Align2::LEFT_CENTER, text, font.clone(), INK);
    };
    if key.press == key.lift {
        line(key.press, format!("{} {}", t("Basma ve bırakma", "Press and release"), mm(key.press)), 0.0);
    } else {
        // Yazılar üst üste binmesin
        let push = (16.0 - (y(key.press) - y(key.lift))).max(0.0) / 2.0;
        line(key.lift, format!("{} {}", t("Bırakma", "Release"), mm(key.lift)), -push);
        line(key.press, format!("{} {}", t("Basma", "Press"), mm(key.press)), push);
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, _: &egui::Context, raw: &mut egui::RawInput) {
        if let Some(rec) = &mut self.recording {
            raw.events.iter().for_each(|e| rec.event(e));
            raw.events.retain(|e| {
                !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_) | egui::Event::Copy | egui::Event::Cut | egui::Event::Paste(_) | egui::Event::PasteImage(_))
            });
        }
        // Canlı testte Boşluk veya Enter düğmelere basmasın.
        if self.live {
            raw.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_)));
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.receive();
        if self.minimize {
            // İlk kareden sonra pencere gösterilir ve daha önceki küçültme isteği boşa gider.
            if ui.ctx().cumulative_frame_nr() > 0 {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                self.minimize = false;
            }
            ui.ctx().request_repaint();
        }
        let frame = egui::Frame::new().fill(DESK).inner_margin(egui::Margin::symmetric(20, 12));
        egui::Panel::top("header").frame(frame).show_separator_line(false).show(ui, |ui| self.header(ui));
        egui::Panel::bottom("footer").frame(frame).show_separator_line(false).show(ui, |ui| self.footer(ui));
        egui::CentralPanel::default().frame(frame).show(ui, |ui| {
            if self.draft.is_none() {
                ui.centered_and_justified(|ui| ui.label(RichText::new(&self.offline).size(18.0).color(MUTED)));
                return;
            }
            ui.add_enabled_ui(self.recording.is_none(), |ui| {
                self.keyboard(ui);
                ui.add_space(6.0);
                self.selection_bar(ui);
            });
            ui.add_space(6.0);
            match self.tab {
                Tab::Keys => self.key_panel(ui),
                Tab::Light => self.light_panel(ui),
                Tab::Macro => self.macro_panel(ui),
            }
        });
        self.restore_dialog(&ui.ctx().clone());
    }

    fn on_exit(&mut self) {
        self.worker.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lift_never_sits_below_press() {
        let mut k = Key { press: 400, lift: 400, ..Default::default() };
        set_press(&mut k, 200);
        assert_eq!((k.press, k.lift), (200, 200));
        k.lift = 150;
        set_press(&mut k, 300);
        assert_eq!((k.press, k.lift), (300, 150));
    }

    #[test]
    fn pending_changes_are_named() {
        let light = Light { mode: 1, slowness: 0, brightness: 4, option: 8, rgb: [0; 3] };
        let b = State {
            profile: 0,
            keys: vec![Key::default(); SLOTS],
            light,
            picture: vec![[0; 3]; SLOTS],
            binds: vec![[0; 4]; SLOTS],
            macros: vec![vec![]; macros::MACROS],
        };
        let mut d = b.clone();
        d.light.mode = 2;
        assert_eq!(changes(&b, &d), "Işık ayarı");
        d.keys[1].press = 5;
        d.binds[7] = [9, 0, 0, 0];
        assert_eq!(changes(&b, &d), "2 tuş ve ışık ayarı");
        d.macros[0] = vec![1];
        assert_eq!(changes(&b, &d), "2 tuş, ışık ayarı ve 1 makro");
    }

    #[test]
    fn light_options_match_the_wire() {
        let old = Light { mode: 7, slowness: 1, brightness: 4, option: 1, rgb: [255; 3] };
        assert_eq!(make_light(old, 4, 2, true, [1, 2, 3]).option, 0x27);
        assert_eq!(make_light(old, 1, 0, false, [1, 2, 3]).option, 0x08);
        assert_eq!(make_light(old, PICTURE_MODE, 0, true, [1, 2, 3]).option, 0x40);
    }
}
