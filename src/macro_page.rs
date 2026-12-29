//! Makro sekmesi: kaydet, düzenle, tuşa ata.
use crate::hid::MACRO_BIND;
use crate::lang::t;
use crate::layout::{FN, KEYS, KeyCap, default_bind};
use crate::macros::{self, MACROS, MAX, Recording, Step};
use crate::{App, CAP_DARK, DESK, INK, MUTED, YELLOW, cap, cap_color, row_name};
use eframe::egui::{self, Rect, RichText, Ui, vec2};

/// Çalışma biçimleri, klavyedeki numara sırasıyla.
fn modes() -> [(&'static str, &'static str); 3] {
    [
        (t("Sayı kadar", "By count"), t("Basınca makroyu tekrar sayısı kadar çalıştırır.", "Runs the macro as many times as the repeat count.")),
        (t("Aç/kapat", "Toggle"), t("Basınca başlar, yeniden basınca durur.", "Starts when you press the key, stops when you press it again.")),
        (t("Basılı tutunca", "While held"), t("Tuş basılı kaldıkça çalışır.", "Runs for as long as you hold the key.")),
    ]
}

fn runs(bind: &[u8; 4], slot: usize) -> bool {
    bind[0] == MACRO_BIND && bind[2] as usize == slot
}

pub fn draw_bind(ui: &Ui, rect: Rect, k: &KeyCap, bind: &[u8; 4], on: bool, hover: bool) {
    let fill = if on { YELLOW } else { cap_color(k) };
    cap(ui, rect, k, fill, on, hover);
    let p = ui.painter().with_clip_rect(rect);
    let (ink, sub) = if on { (DESK, DESK) } else { (INK, YELLOW) };
    p.text(rect.min + vec2(8.0, 6.0), egui::Align2::LEFT_TOP, k.name(), egui::FontId::proportional(15.0), ink);
    if bind[0] == MACRO_BIND {
        let text = format!("M{}", bind[2] as u16 + 1);
        p.text(rect.left_bottom() + vec2(8.0, -6.0), egui::Align2::LEFT_BOTTOM, text, egui::FontId::proportional(13.0), sub);
    }
}

impl App {
    /// Tek tuş seçilince o tuşun makrosu açılır.
    pub fn show_bound_macro(&mut self) {
        let (Some(draft), 1) = (&self.draft, self.selected.len()) else { return };
        let b = draft.binds[*self.selected.first().unwrap()];
        if b[0] == MACRO_BIND && (b[2] as usize) < MACROS {
            (self.macro_slot, self.macro_mode) = (b[2] as usize, b[1].min(2));
        }
    }

    fn stop_recording(&mut self) {
        let (Some(rec), Some(draft)) = (self.recording.take(), &mut self.draft) else { return };
        let m = &mut draft.macros[self.macro_slot];
        let repeat = macros::decode(m).map_or(1, |x| x.0);
        // Hiçbir tuşa basılmadıysa eski makro kalır.
        if let Some(new) = macros::encode(repeat, &rec.closed()).filter(|r| !r.is_empty()) {
            *m = new;
        }
        if rec.full {
            let text = t("Makro doldu, kayıt durduruldu.", "The macro is full, recording stopped.");
            self.note = Some((text.into(), false));
        }
    }

    pub fn macro_panel(&mut self, ui: &mut Ui) {
        if self.recording.as_ref().is_some_and(|r| r.full) {
            self.stop_recording();
        }
        let recording = self.recording.is_some();
        ui.horizontal(|ui| {
            let Some(draft) = &self.draft else { return };
            ui.add_enabled_ui(!recording && !self.busy, |ui| {
                ui.spacing_mut().button_padding.x = 8.0;
                for m in 0..MACROS {
                    let empty = draft.macros[m].is_empty();
                    let current = m == self.macro_slot;
                    let color = if current { DESK } else if empty { MUTED } else { YELLOW };
                    let b = egui::Button::selectable(current, RichText::new(format!("M{}", m + 1)).color(color)).min_size(vec2(38.0, 0.0));
                    let r = ui.add(b).on_hover_text(if empty { t("Boş", "Empty") } else { t("Dolu", "In use") });
                    if r.clicked() {
                        self.macro_slot = m;
                    }
                }
            });
            let keys: Vec<_> = KEYS.iter().filter(|k| runs(&draft.binds[k.slot], self.macro_slot)).map(|k| k.name()).collect();
            let text = if keys.is_empty() {
                t("Tuşa atanmadı", "Not on any key").into()
            } else {
                format!("{} {}", t("Tuşu:", "Key:"), keys.join(", "))
            };
            ui.add(egui::Label::new(RichText::new(text).color(MUTED)).truncate());
        });
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(560.0);
                self.macro_settings(ui);
            });
            ui.vertical(|ui| self.macro_steps(ui));
        });
    }

    fn macro_settings(&mut self, ui: &mut Ui) {
        let slot = self.macro_slot;
        let Some(draft) = &mut self.draft else { return };
        let decoded = macros::decode(&draft.macros[slot]);
        let (mut start, mut stop) = (false, false);
        ui.horizontal(|ui| {
            if self.recording.is_some() {
                let b = egui::Button::new(RichText::new(t("Kaydı durdur", "Stop recording")).strong().color(DESK)).fill(YELLOW);
                stop = ui.add(b).clicked();
                ui.label(RichText::new(t("Kaydediliyor, tuşlara bas.", "Recording, press your keys.")).color(YELLOW));
                return;
            }
            start = ui
                .add_enabled(!self.busy, egui::Button::new(t("Kaydı başlat", "Record")))
                .on_hover_text(t("Bastığın tuşlar ve aralarındaki süreler kaydedilir. Bu makronun eski hâli silinir.", "Records the keys you press and the time between them. Replaces this macro."))
                .clicked();
            let clear = ui
                .add_enabled(!self.busy && !draft.macros[slot].is_empty(), egui::Button::new(t("Makroyu sil", "Delete macro")))
                .on_hover_text(t(
                    "Atandığı tuşlar eski işlevine döner. Makrolar üç profilde ortaktır; başka profildeki atamayı orada kaldır.",
                    "Its keys go back to normal. Macros are shared by all three profiles; remove it from keys in other profiles there.",
                ));
            if clear.clicked() {
                draft.macros[slot].clear();
                for k in KEYS.iter().filter(|k| runs(&draft.binds[k.slot], slot)).map(|k| k.slot).collect::<Vec<_>>() {
                    draft.binds[k] = default_bind(k);
                }
            }
            let used = draft.macros[slot].len() * 100 / MAX;
            let used = if crate::lang::english() { format!("{used}%") } else { format!("%{used}") };
            ui.label(RichText::new(used).color(MUTED))
                .on_hover_text(t("Makronun doluluğu", "How full the macro is"));
        });
        ui.add_enabled_ui(self.recording.is_none() && !self.busy, |ui| {
            let editable = decoded.filter(|d| !d.1.is_empty());
            ui.add_enabled_ui(editable.is_some(), |ui| {
                let (mut repeat, mut steps) = editable.clone().unwrap_or((1, vec![]));
                let mut changed = false;
                ui.horizontal(|ui| {
                    let l = row_name(ui, t("Tekrar sayısı", "Repeat count"));
                    changed |= ui.add(egui::DragValue::new(&mut repeat).range(1..=u16::MAX)).labelled_by(l.id).changed();
                });
                ui.horizontal(|ui| {
                    let l = row_name(ui, t("Bütün süreler", "All delays"));
                    ui.add(egui::DragValue::new(&mut self.same_delay).range(1..=u16::MAX).suffix(" ms")).labelled_by(l.id);
                    if ui.button(t("Hepsine uygula", "Set for all")).clicked() {
                        steps.iter_mut().for_each(|s| s.delay = self.same_delay);
                        changed = true;
                    }
                });
                if changed {
                    store(&mut draft.macros[slot], repeat, &steps, &mut self.note);
                }
            });
            ui.horizontal(|ui| {
                row_name(ui, t("Çalışma biçimi", "Runs"));
                for (i, (name, hint)) in modes().into_iter().enumerate() {
                    ui.selectable_value(&mut self.macro_mode, i as u8, name).on_hover_text(hint);
                }
            });
            ui.horizontal(|ui| {
                let keys: Vec<usize> = self.selected.iter().copied().filter(|s| *s != FN).collect();
                let bind = [MACRO_BIND, self.macro_mode, slot as u8, 0];
                let ready = !draft.macros[slot].is_empty() && keys.iter().any(|k| draft.binds[*k] != bind);
                let label = format!("M{} {}", slot + 1, t("makrosunu seçili tuşa ata", "to the selected key"));
                let label = if crate::lang::english() { format!("Assign {label}") } else { label };
                let assign = ui
                    .add_enabled(ready, egui::Button::new(label))
                    .on_disabled_hover_text(t("Önce makroyu kaydet ve klavyeden Fn dışında bir tuş seç.", "Record the macro first, then pick a key other than Fn on the keyboard."));
                if assign.clicked() {
                    keys.iter().for_each(|k| draft.binds[*k] = bind);
                }
                let bound = keys.iter().any(|k| draft.binds[*k][0] == MACRO_BIND);
                if ui.add_enabled(bound, egui::Button::new(t("Atamayı kaldır", "Unassign"))).clicked() {
                    for k in keys.into_iter().filter(|k| draft.binds[*k][0] == MACRO_BIND).collect::<Vec<_>>() {
                        draft.binds[k] = default_bind(k);
                    }
                }
            });
        });
        if start {
            (self.recording, self.note) = (Some(Recording::default()), None);
        }
        if stop {
            self.stop_recording();
        }
    }

    fn macro_steps(&mut self, ui: &mut Ui) {
        let Some(draft) = &mut self.draft else { return };
        let raw = &mut draft.macros[self.macro_slot];
        let recorded = self.recording.as_ref().map(|r| (1, r.steps.clone()));
        let live = recorded.is_some();
        let Some((repeat, mut steps)) = recorded.or_else(|| macros::decode(raw)) else {
            ui.label(RichText::new(t("Bu makroda fare hareketi var; burada düzenlenemez.", "This macro moves the mouse, so it cannot be edited here.")).color(MUTED));
            return;
        };
        if steps.is_empty() && !live {
            ui.label(RichText::new(t("Bu makro boş. Kaydı başlat ve tuşlara bas.", "This macro is empty. Click Record and press your keys.")).color(MUTED));
        }
        let (mut changed, mut gone) = (false, None);
        let area = egui::ScrollArea::vertical().id_salt((self.macro_slot, live)).auto_shrink([false, false]).stick_to_bottom(live);
        area.show(ui, |ui| {
            ui.add_enabled_ui(!live && !self.busy, |ui| {
                for (i, Step { code, down, delay }) in steps.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let act = if *down { t("Bas", "Press") } else { t("Bırak", "Release") };
                        let layout = egui::Layout::left_to_right(egui::Align::Center);
                        let l = ui.allocate_ui_with_layout(vec2(200.0, 30.0), layout, |ui| {
                            ui.set_min_width(200.0);
                            ui.label(RichText::new(format!("{}.", i + 1)).color(MUTED));
                            ui.label(RichText::new(act).color(if *down { YELLOW } else { MUTED }));
                            ui.label(macros::code_name(*code))
                        });
                        let d = egui::DragValue::new(delay).range(1..=u16::MAX).suffix(" ms");
                        changed |= ui.add(d).labelled_by(l.inner.id).on_hover_text(t("Sonraki adıma kadar geçen süre", "Time until the next step")).changed();
                        let b = egui::Button::new(t("Sil", "Delete")).fill(CAP_DARK);
                        if ui.add(b).on_hover_text(t("Basışı ve bırakışı birlikte siler", "Deletes the press together with its release")).clicked() {
                            gone = Some(i);
                        }
                    });
                }
            });
        });
        if let Some(i) = gone {
            macros::remove(&mut steps, i);
            changed = true;
        }
        if changed {
            store(raw, repeat, &steps, &mut self.note);
        }
    }
}

fn store(raw: &mut Vec<u8>, repeat: u16, steps: &[Step], note: &mut Option<(String, bool)>) {
    match macros::encode(repeat, steps) {
        Some(new) => *raw = new,
        None => *note = Some((t("Makro bu sürelerle sığmıyor. 127 ms'den uzun süreler iki kat yer kaplar.", "The macro does not fit with these delays. Delays over 127 ms take twice the space.").into(), false)),
    }
}
