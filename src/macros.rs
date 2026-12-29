//! Makronun klavyedeki biçimi: 2 bayt tekrar sayısı, sonra adımlar, en sonda dört sıfır.
use crate::layout::{KEYS, USAGES};
use crate::lang::t;
use eframe::egui::{Event, Key};
use std::collections::BTreeSet;
use std::time::Instant;

/// Firmware yuvayı sınamaz: 16 ve üstüne yazmak klavyenin belleğini bozar.
pub const MACROS: usize = 16;
/// 56 baytlık 4 sayfa, sondaki dört sıfır hariç.
pub const MAX: usize = 220;
const MOUSE_MOVE: u8 = 0xF9;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Step {
    pub code: u8,
    pub down: bool,
    /// Bu adımdan sonra beklenen süre (ms).
    pub delay: u16,
}

fn step_len(b: &[u8]) -> usize {
    if b[0] != MOUSE_MOVE && b[1] & 0x7F != 0 { 2 } else { 4 }
}

/// Bitiş işaretine kadar olan baytlar; işaret henüz okunmadıysa `None`.
pub fn trim(raw: &[u8]) -> Option<&[u8]> {
    if raw.starts_with(&[0xFF; 4]) {
        return Some(&[]); // hiç yazılmamış yer
    }
    let mut i = 2;
    loop {
        let b = raw.get(i..i + 4)?;
        if b == [0; 4] {
            return Some(if i == 2 { &[] } else { &raw[..i] });
        }
        i += step_len(b);
    }
}

/// Fare hareketi gibi burada düzenlenemeyen adım varsa `None`.
pub fn decode(raw: &[u8]) -> Option<(u16, Vec<Step>)> {
    if raw.is_empty() {
        return Some((1, vec![]));
    }
    let (mut steps, mut i) = (vec![], 2);
    while i < raw.len() {
        let b = raw.get(i..i + 2)?;
        if b[0] == MOUSE_MOVE {
            return None;
        }
        let n = step_len(b);
        let delay = if n == 2 { (b[1] & 0x7F).into() } else { u16::from_le_bytes(raw.get(i + 2..i + 4)?.try_into().ok()?) };
        steps.push(Step { code: b[0], down: b[1] & 0x80 != 0, delay });
        i += n;
    }
    Some((u16::from_le_bytes([raw[0], raw[1]]), steps))
}

/// Klavyedeki yere sığmıyorsa `None`.
pub fn encode(repeat: u16, steps: &[Step]) -> Option<Vec<u8>> {
    if steps.is_empty() {
        return Some(vec![]);
    }
    let mut raw = repeat.max(1).to_le_bytes().to_vec();
    for s in steps {
        let (flag, delay) = (if s.down { 0x80 } else { 0 }, s.delay.max(1));
        if delay < 128 {
            raw.extend([s.code, flag | delay as u8]);
        } else {
            raw.extend([s.code, flag]);
            raw.extend(delay.to_le_bytes());
        }
    }
    (raw.len() <= MAX).then_some(raw)
}

/// Basışı bırakışıyla birlikte siler; tuş basılı kalmasın.
pub fn remove(steps: &mut Vec<Step>, i: usize) {
    let s = steps[i];
    let partner = |p: &Step| p.code == s.code && p.down != s.down;
    let other = if s.down {
        steps[i..].iter().position(partner).map(|n| i + n)
    } else {
        steps[..i].iter().rposition(partner)
    };
    steps.remove(i);
    if let Some(o) = other {
        steps.remove(if o > i { o - 1 } else { o });
    }
}

#[rustfmt::skip]
/// Basılan tuşun yerine göre kod; Backslash bu ISO klavyede 50 numaralı tuştur.
const CODES: &[(Key, u8)] = &[
    (Key::A, 4), (Key::B, 5), (Key::C, 6), (Key::D, 7), (Key::E, 8), (Key::F, 9), (Key::G, 10), (Key::H, 11),
    (Key::I, 12), (Key::J, 13), (Key::K, 14), (Key::L, 15), (Key::M, 16), (Key::N, 17), (Key::O, 18), (Key::P, 19),
    (Key::Q, 20), (Key::R, 21), (Key::S, 22), (Key::T, 23), (Key::U, 24), (Key::V, 25), (Key::W, 26), (Key::X, 27),
    (Key::Y, 28), (Key::Z, 29), (Key::Num1, 30), (Key::Num2, 31), (Key::Num3, 32), (Key::Num4, 33), (Key::Num5, 34),
    (Key::Num6, 35), (Key::Num7, 36), (Key::Num8, 37), (Key::Num9, 38), (Key::Num0, 39), (Key::Enter, 40),
    (Key::Escape, 41), (Key::Backspace, 42), (Key::Tab, 43), (Key::Space, 44), (Key::Minus, 45), (Key::Equals, 46),
    (Key::OpenBracket, 47), (Key::CloseBracket, 48), (Key::Backslash, 50), (Key::Semicolon, 51), (Key::Quote, 52),
    (Key::Backtick, 53), (Key::Comma, 54), (Key::Period, 55), (Key::Slash, 56), (Key::CapsLock, 57),
    (Key::F1, 58), (Key::F2, 59), (Key::F3, 60), (Key::F4, 61), (Key::F5, 62), (Key::F6, 63), (Key::F7, 64),
    (Key::F8, 65), (Key::F9, 66), (Key::F10, 67), (Key::F11, 68), (Key::F12, 69), (Key::PrintScreen, 70),
    (Key::ScrollLock, 71), (Key::Pause, 72), (Key::Insert, 73), (Key::Home, 74), (Key::PageUp, 75), (Key::Delete, 76),
    (Key::End, 77), (Key::PageDown, 78), (Key::ArrowRight, 79), (Key::ArrowLeft, 80), (Key::ArrowDown, 81),
    (Key::ArrowUp, 82), (Key::IntlBackslash, 100), (Key::Menu, 101), (Key::ControlLeft, 224), (Key::ShiftLeft, 225),
    (Key::AltLeft, 226), (Key::SuperLeft, 227), (Key::ControlRight, 228), (Key::ShiftRight, 229), (Key::AltRight, 230),
    (Key::SuperRight, 231),
];

pub fn code_name(code: u8) -> String {
    if let Some(k) = KEYS.iter().find(|k| USAGES[k.slot] == code) {
        return k.name().into();
    }
    match CODES.iter().find(|c| c.1 == code) {
        Some((key, _)) => key.name().into(),
        None if (0xF0..=0xF4).contains(&code) => format!("{} {}", t("Fare", "Mouse"), code - 0xEF),
        None => format!("0x{code:02X}"),
    }
}

/// Süren kayıt.
#[derive(Default)]
pub struct Recording {
    pub steps: Vec<Step>,
    pub full: bool,
    down: BTreeSet<u8>,
    last: Option<Instant>,
}

impl Recording {
    pub fn event(&mut self, e: &Event) {
        // egui Ctrl+C, X ve V basışlarını tuş olarak değil, pano olayı olarak bildirir.
        let (key, pressed) = match e {
            Event::Copy => (Key::C, true),
            Event::Cut => (Key::X, true),
            Event::Paste(_) | Event::PasteImage(_) => (Key::V, true),
            Event::Key { key, physical_key, pressed, .. } => (physical_key.unwrap_or(*key), *pressed),
            _ => return,
        };
        let Some(&(_, code)) = CODES.iter().find(|c| c.0 == key) else { return };
        if key == Key::V && !pressed && !self.down.contains(&code) && self.down.iter().any(|c| matches!(c, 224 | 228)) {
            self.push(code, true, Instant::now()); // pano boşken basış hiç bildirilmez
        }
        self.push(code, pressed, Instant::now());
    }

    fn push(&mut self, code: u8, down: bool, now: Instant) {
        if self.full || self.down.contains(&code) == down {
            return; // tekrar eden basış ya da kayıttan önce basılmış tuş
        }
        let (steps, held) = (self.steps.clone(), self.down.clone());
        if let (Some(s), Some(last)) = (self.steps.last_mut(), self.last) {
            s.delay = now.duration_since(last).as_millis().clamp(1, u16::MAX.into()) as u16;
        }
        self.steps.push(Step { code, down, delay: 10 });
        if down { self.down.insert(code) } else { self.down.remove(&code) };
        self.last = Some(now);
        if encode(1, &self.closed()).is_none() {
            (self.steps, self.down, self.full) = (steps, held, true);
        }
    }

    /// Basılı kalan tuşlar sonda bırakılır.
    pub fn closed(&self) -> Vec<Step> {
        let release = |&code: &u8| Step { code, down: false, delay: 10 };
        self.steps.iter().copied().chain(self.down.iter().map(release)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn step(code: u8, down: bool, delay: u16) -> Step {
        Step { code, down, delay }
    }

    #[test]
    fn factory_macro_survives_a_round_trip() {
        // Klavyeden okunan fabrika makrosu: 5 kez "abc "
        let raw = [5, 0, 4, 0x9E, 4, 0x1E, 5, 0x9E, 5, 0x1E, 6, 0x9E, 6, 0x1E, 0x2C, 0x9E, 0x2C, 0x1E];
        let page = [&raw[..], &[0; 46]].concat();
        assert_eq!(trim(&page), Some(&raw[..]));
        let (repeat, steps) = decode(&raw).unwrap();
        assert_eq!((repeat, steps.len(), steps[0]), (5, 8, step(4, true, 30)));
        assert_eq!(encode(repeat, &steps).unwrap(), raw);
    }

    #[test]
    fn long_delays_and_empty_slots() {
        let steps = [step(4, true, 127), step(4, false, 128), step(5, true, 256), step(5, false, 65535)];
        let raw = encode(1, &steps).unwrap();
        assert_eq!(raw[2..8], [4, 0xFF, 4, 0, 128, 0]);
        assert_eq!(decode(&raw).unwrap().1, steps);
        assert_eq!(trim(&[&raw[..], &[0; 4]].concat()), Some(&raw[..]));
        assert_eq!(trim(&raw), None); // devamı sonraki sayfada
        assert_eq!((trim(&[0xFF; 64]), trim(&[0; 64])), (Some(&[][..]), Some(&[][..])));
        assert_eq!(decode(&[1, 0, 0xF9, 10, 5, 5]), None);
    }

    #[test]
    fn deleting_a_step_never_leaves_a_key_held() {
        let all = [step(4, true, 1), step(5, true, 2), step(4, false, 3), step(5, false, 4), step(4, true, 5), step(4, false, 6)];
        for i in 0..all.len() {
            let mut s = all.to_vec();
            remove(&mut s, i);
            assert_eq!(s.len(), 4);
            for code in [4, 5] {
                let mut held = false;
                for x in s.iter().filter(|x| x.code == code) {
                    assert_ne!(held, x.down);
                    held = x.down;
                }
                assert!(!held);
            }
        }
    }

    #[test]
    fn recording_keeps_timing_and_stops_when_full() {
        let (t0, mut r) = (Instant::now(), Recording::default());
        r.push(5, false, t0); // kayıttan önce basılmış
        r.push(4, true, t0);
        r.push(4, true, t0 + Duration::from_millis(30)); // otomatik tekrar
        r.push(4, false, t0 + Duration::from_millis(80));
        assert_eq!(r.steps, [step(4, true, 80), step(4, false, 10)]);
        r.push(224, true, t0 + Duration::from_millis(100));
        assert_eq!(r.closed().last(), Some(&step(224, false, 10)));
        for i in 0..200 {
            r.push(4, i % 2 == 0, t0 + Duration::from_secs(1 + i));
        }
        assert!(r.full && encode(1, &r.closed()).is_some());
    }

    #[test]
    fn every_key_on_the_board_can_be_recorded() {
        for k in KEYS.iter().filter(|k| k.slot != 65) {
            assert!(CODES.iter().any(|c| c.1 == USAGES[k.slot]), "{}", k.label);
        }
    }
}
