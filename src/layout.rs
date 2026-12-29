//! Türkçe Q, 69 tuş (68 + ISO "<" tuşu). Birim: bir standart tuş genişliği.
use crate::lang::t;

pub struct KeyCap {
    pub slot: usize,
    pub label: &'static str,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl KeyCap {
    pub fn name(&self) -> &'static str {
        if self.slot == 41 { t("Boşluk", "Space") } else { self.label }
    }
}

const fn k(slot: usize, label: &'static str, x: f32, y: f32, w: f32) -> KeyCap {
    KeyCap { slot, label, x, y, w, h: 1.0 }
}

#[rustfmt::skip]
pub const KEYS: &[KeyCap] = &[
    k(1, "Esc", 0., 0., 1.), k(7, "1", 1., 0., 1.), k(13, "2", 2., 0., 1.), k(19, "3", 3., 0., 1.),
    k(25, "4", 4., 0., 1.), k(31, "5", 5., 0., 1.), k(37, "6", 6., 0., 1.), k(43, "7", 7., 0., 1.),
    k(49, "8", 8., 0., 1.), k(55, "9", 9., 0., 1.), k(61, "0", 10., 0., 1.), k(67, "*", 11., 0., 1.),
    k(73, "-", 12., 0., 1.), k(79, "Backspace", 13., 0., 2.), k(85, "Del", 15., 0., 1.),
    k(2, "Tab", 0., 1., 1.5), k(8, "Q", 1.5, 1., 1.), k(14, "W", 2.5, 1., 1.), k(20, "E", 3.5, 1., 1.),
    k(26, "R", 4.5, 1., 1.), k(32, "T", 5.5, 1., 1.), k(38, "Y", 6.5, 1., 1.), k(44, "U", 7.5, 1., 1.),
    k(50, "I", 8.5, 1., 1.), k(56, "O", 9.5, 1., 1.), k(62, "P", 10.5, 1., 1.), k(68, "Ğ", 11.5, 1., 1.),
    k(74, "Ü", 12.5, 1., 1.), k(86, "PgUp", 15., 1., 1.),
    k(3, "Caps", 0., 2., 1.75), k(9, "A", 1.75, 2., 1.), k(15, "S", 2.75, 2., 1.), k(21, "D", 3.75, 2., 1.),
    k(27, "F", 4.75, 2., 1.), k(33, "G", 5.75, 2., 1.), k(39, "H", 6.75, 2., 1.), k(45, "J", 7.75, 2., 1.),
    k(51, "K", 8.75, 2., 1.), k(57, "L", 9.75, 2., 1.), k(63, "Ş", 10.75, 2., 1.), k(69, "İ", 11.75, 2., 1.),
    k(75, ",", 12.75, 2., 1.), KeyCap { slot: 81, label: "Enter", x: 13.75, y: 1., w: 1.25, h: 2. },
    k(87, "PgDn", 15., 2., 1.),
    k(4, "Shift", 0., 3., 1.25), k(10, "<", 1.25, 3., 1.), k(16, "Z", 2.25, 3., 1.), k(22, "X", 3.25, 3., 1.),
    k(28, "C", 4.25, 3., 1.), k(34, "V", 5.25, 3., 1.), k(40, "B", 6.25, 3., 1.), k(46, "N", 7.25, 3., 1.),
    k(52, "M", 8.25, 3., 1.), k(58, "Ö", 9.25, 3., 1.), k(64, "Ç", 10.25, 3., 1.), k(70, ".", 11.25, 3., 1.),
    k(76, "Shift", 12.25, 3., 1.75), k(82, "↑", 14., 3., 1.), k(88, "End", 15., 3., 1.),
    k(5, "Ctrl", 0., 4., 1.25), k(11, "Win", 1.25, 4., 1.25), k(17, "Alt", 2.5, 4., 1.25),
    k(41, "Boşluk", 3.75, 4., 6.25), k(59, "AltGr", 10., 4., 1.), k(65, "Fn", 11., 4., 1.),
    k(71, "Ctrl", 12., 4., 1.), k(77, "←", 13., 4., 1.), k(83, "↓", 14., 4., 1.), k(89, "→", 15., 4., 1.),
];

/// Yuva sırasıyla tuşların fabrika kodları (USB HID); Fn'in ve boş yuvaların kodu yoktur.
#[rustfmt::skip]
pub const USAGES: [u8; 90] = [
    0, 41, 43, 57, 225, 224, 0, 30, 20, 4, 100, 227, 0, 31, 26, 22, 29, 226,
    0, 32, 8, 7, 27, 0, 0, 33, 21, 9, 6, 0, 0, 34, 23, 10, 25, 0,
    0, 35, 28, 11, 5, 44, 0, 36, 24, 13, 17, 0, 0, 37, 12, 14, 16, 0,
    0, 38, 18, 15, 54, 230, 0, 39, 19, 51, 55, 0, 0, 45, 47, 52, 56, 228,
    0, 46, 48, 50, 229, 80, 0, 42, 0, 40, 82, 81, 0, 76, 75, 78, 77, 79,
];
pub const FN: usize = 65;

/// Atama kaldırılınca tuşun döneceği fabrika işlevi.
pub fn default_bind(slot: usize) -> [u8; 4] {
    if slot == FN { [0x0A, 1, 0, 0] } else { [0, 0, USAGES[slot], 0] }
}

#[test]
fn every_key_has_its_own_slot_and_place() {
    let slots: std::collections::HashSet<_> = KEYS.iter().map(|k| k.slot).collect();
    assert_eq!((KEYS.len(), slots.len()), (69, 69));
    for (i, a) in KEYS.iter().enumerate() {
        assert!(a.x + a.w <= 16.0 && a.y + a.h <= 5.0);
        for b in &KEYS[i + 1..] {
            let apart = a.x + a.w <= b.x || b.x + b.w <= a.x || a.y + a.h <= b.y || b.y + b.h <= a.y;
            assert!(apart, "{} / {}", a.label, b.label);
        }
    }
}
