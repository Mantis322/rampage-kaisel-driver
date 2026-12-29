//! Kaisel (RongYuan RY5088) ayar protokolü: 64 baytlık HID feature raporları.
use crate::lang::t;
use crate::macros::{self, MACROS};
use hidapi::{HidApi, HidDevice};
use serde::{Deserialize, Serialize};
use std::{fs, path::{Path, PathBuf}, thread::sleep, time::Duration};

pub const SLOTS: usize = 126;
/// Klavyedeki 5 renk deseninin (0-4) boş olanı. Firmware yuvayı sınamaz: 6 ve üstü belleği bozar.
pub const PICTURE_SLOT: u8 = 4;
pub const PICTURE_MODE: u8 = 13;
pub const RAPID_TRIGGER: u8 = 0x80;
pub const UNITS_PER_MM: f32 = 200.0;

/// Tuşa atanmış makro: [MACRO_BIND, çalışma biçimi, makro sırası, 0].
pub const MACRO_BIND: u8 = 9;

const VID: u16 = 0x3151;
const PID: u16 = 0x5029;
const MODEL: u32 = 3114;
const MIN_FIRMWARE: u16 = 0x0500; // eski sürümlerde bir sayım 0,005 mm değil
const GAP: Duration = Duration::from_millis(12);
const FLASH_SETTLE: Duration = Duration::from_millis(250);
const LIGHT_SETTLE: Duration = Duration::from_millis(400); // yeni kare çizilsin

type Packet = [u8; 64];
type Res<T> = Result<T, String>;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Key {
    pub press: u16,
    pub lift: u16,
    pub rt_press: u16,
    pub rt_lift: u16,
    pub dead: u16,
    pub mode: u8,
}

impl Key {
    pub fn rapid(&self) -> bool {
        self.mode & RAPID_TRIGGER != 0
    }

    fn columns(&self) -> [(u8, u16); 6] {
        [
            (0, self.press),
            (1, self.lift),
            (2, self.rt_press),
            (3, self.rt_lift),
            (6, self.dead),
            (7, self.mode.into()),
        ]
    }
}

/// Klavyenin 0x87 yanıtındaki ham sıra; hız ters saklanır (0 en hızlı).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light {
    pub mode: u8,
    pub slowness: u8,
    pub brightness: u8,
    pub option: u8,
    pub rgb: [u8; 3],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    pub profile: u8,
    pub keys: Vec<Key>,
    pub light: Light,
    pub picture: Vec<[u8; 3]>,
    /// Tuşların işlevi. Makrodan önceki sürümlerin yedeğinde bu ikisi yoktur.
    #[serde(default)]
    pub binds: Vec<[u8; 4]>,
    /// Bütün profillerde ortak; bitiş işaretine kadar ham baytlar.
    #[serde(default)]
    pub macros: Vec<Vec<u8>>,
}

impl State {
    /// Yedek dosyası elle değiştirilmiş olabilir; aralık dışı değer klavyeye gitmemeli.
    fn check(&self) -> Res<()> {
        let depth = 20..=680;
        let ok = self.profile < 3
            && self.keys.len() == SLOTS
            && self.picture.len() == SLOTS
            && self.binds.len() == SLOTS
            && self.macros.len() == MACROS
            && self.macros.iter().all(|m| macros::trim(&[&m[..], &[0; 6]].concat()) == Some(&m[..]))
            && self.light.mode <= 25
            && self.light.slowness <= 4
            && self.light.brightness <= 4
            && crate::layout::KEYS.iter().all(|k| {
                let v = &self.keys[k.slot];
                depth.contains(&v.press)
                    && depth.contains(&v.lift)
                    && (1..=680).contains(&v.rt_press)
                    && (1..=680).contains(&v.rt_lift)
                    && v.dead <= 680
            });
        if ok { Ok(()) } else { Err(t("Ayarlar geçerli aralığın dışında; hiçbir şey yazılmadı.", "The settings are out of range; nothing was written.").into()) }
    }
}

fn packet(head: &[u8], data: &[u8], checksum_at: usize) -> Packet {
    let mut p = [0; 64];
    p[..head.len()].copy_from_slice(head);
    p[8..8 + data.len()].copy_from_slice(data);
    let sum = p[..checksum_at].iter().fold(0u8, |a, b| a.wrapping_add(*b));
    p[checksum_at] = 255 - sum;
    p
}

/// Yalnızca değişen değerler; son paketteki bayrak flash belleğe kaydettirir.
fn key_packets(old: &[Key], new: &[Key]) -> Vec<Packet> {
    let mut changes = vec![];
    for k in crate::layout::KEYS {
        let pairs = old[k.slot].columns().into_iter().zip(new[k.slot].columns());
        changes.extend(pairs.filter(|(a, b)| a != b).map(|(_, (op, v))| (k.slot as u8, op, v)));
    }
    let n = changes.len();
    changes
        .into_iter()
        .enumerate()
        .map(|(i, (slot, op, v))| {
            let width = if op == 7 { 1 } else { 2 };
            packet(&[0x65, op, 0, slot, (i + 1 == n) as u8], &v.to_le_bytes()[..width], 7)
        })
        .collect()
}

fn picture_packets(picture: &[[u8; 3]]) -> Vec<Packet> {
    let pages: Vec<_> = picture.as_flattened().chunks(56).collect();
    let last = pages.len() - 1;
    let page = |(i, c): (usize, &&[u8])| {
        packet(&[0x0C, PICTURE_SLOT, 0xFF, i as u8, c.len() as u8, (i == last) as u8], c, 7)
    };
    pages.iter().enumerate().map(page).collect()
}

fn light_packet(l: &Light) -> Packet {
    let [r, g, b] = l.rgb;
    packet(&[0x07, l.mode, l.slowness, l.brightness, l.option, r, g, b], &[], 8)
}

/// Kapalı kip (0) LED'leri söndürmez, son kareyi dondurur; önce karanlık bir kare çizdirilir.
fn light_packets(l: &Light) -> Vec<Packet> {
    let dark = Light { mode: 1, brightness: 0, ..*l };
    let first = (l.mode == 0).then(|| light_packet(&dark));
    first.into_iter().chain([light_packet(l)]).collect()
}

fn bind_packets(profile: u8, old: &[[u8; 4]], new: &[[u8; 4]]) -> Vec<Packet> {
    let changed = crate::layout::KEYS.iter().filter(|k| old[k.slot] != new[k.slot]);
    changed.map(|k| packet(&[0x0A, profile, k.slot as u8, 0, 0, 1, 0], &new[k.slot], 7)).collect()
}

/// Hep dört sayfa: gönderilmeyen sayfada önceki makronun kuyruğu kalıyor.
fn macro_packets(slot: usize, raw: &[u8]) -> Vec<Packet> {
    assert!(slot < MACROS && raw.len() <= macros::MAX);
    let mut data = [0; 4 * 56];
    data[..raw.len()].copy_from_slice(raw);
    let page = |(i, c): (usize, &[u8])| packet(&[0x0B, slot as u8, i as u8, 56, (i == 3) as u8], c, 7);
    data.chunks(56).enumerate().map(page).collect()
}

pub struct Device(HidDevice);

fn open_usage(api: &HidApi, usage: u16) -> Res<HidDevice> {
    api.device_list()
        .find(|d| {
            d.vendor_id() == VID && d.product_id() == PID && d.usage_page() == 0xFFFF && d.usage() == usage
        })
        .ok_or(t("Klavye bulunamadı. USB kablosunu kontrol et.", "Keyboard not found. Check the USB cable."))?
        .open_device(api)
        .map_err(|e| format!("{}: {e}", t("Klavye açılamadı", "The keyboard could not be opened")))
}

/// Canlı basma derinliği bu kanaldan akar.
pub fn open_live(api: &HidApi) -> Res<HidDevice> {
    let hint = t(
        "Mac'te Sistem Ayarları > Gizlilik ve Güvenlik > Giriş İzleme bölümünden Kaisel'e izin ver.",
        "On a Mac, allow Kaisel in System Settings > Privacy & Security > Input Monitoring.",
    );
    open_usage(api, 1).map_err(|e| if cfg!(target_os = "macos") { format!("{e} {hint}") } else { e })
}

pub fn parse_live(report: &[u8]) -> Option<(usize, u16)> {
    match report {
        [5, 0x1B, lo, hi, slot, ..] if (*slot as usize) < SLOTS => {
            Some((*slot as usize, u16::from_le_bytes([*lo, *hi])))
        }
        _ => None,
    }
}

impl Device {
    pub fn open(api: &HidApi) -> Res<Self> {
        let dev = Self(open_usage(api, 2)?);
        let r = dev.get(&[0x8F], true)?;
        let model = u32::from_le_bytes([r[1], r[2], r[3], r[4]]);
        let firmware = u16::from_le_bytes([r[7], r[8]]);
        if model != MODEL || firmware < MIN_FIRMWARE {
            return Err(format!("{} (model {model}, firmware {firmware:04x}).", t("Bu klavye desteklenmiyor", "This keyboard is not supported")));
        }
        Ok(dev)
    }

    fn send(&self, p: &Packet) -> Res<()> {
        let mut buf = [0; 65];
        buf[1..].copy_from_slice(p);
        self.0.send_feature_report(&buf).map_err(|e| format!("{}: {e}", t("Klavyeye yazılamadı", "Could not write to the keyboard")))?;
        sleep(GAP);
        Ok(())
    }

    fn get(&self, head: &[u8], echo: bool) -> Res<Packet> {
        for _ in 0..3 {
            self.send(&packet(head, &[], 7))?;
            let mut buf = [0; 65];
            self.0.get_feature_report(&mut buf).map_err(|e| format!("{}: {e}", t("Klavye okunamadı", "Could not read the keyboard")))?;
            if !echo || buf[1] == head[0] {
                return Ok(buf[1..].try_into().unwrap());
            }
        }
        Err(t("Klavye yanıt vermedi.", "The keyboard did not answer.").into())
    }

    fn column(&self, op: u8, pages: u8) -> Res<Vec<u8>> {
        let mut out = vec![];
        for page in 0..pages {
            out.extend(self.get(&[0xE5, op, 1, page], false)?);
        }
        Ok(out)
    }

    pub fn profile(&self) -> Res<u8> {
        Ok(self.get(&[0x84], true)?[1])
    }

    pub fn light(&self) -> Res<Light> {
        let l = self.get(&[0x87], true)?;
        Ok(Light { mode: l[1], slowness: l[2], brightness: l[3], option: l[4], rgb: [l[5], l[6], l[7]] })
    }

    pub fn set_profile(&self, profile: u8) -> Res<()> {
        assert!(profile < 3);
        self.send(&packet(&[0x04, profile], &[], 7))?;
        sleep(FLASH_SETTLE);
        Ok(())
    }

    pub fn set_live(&self, on: bool) -> Res<()> {
        self.send(&packet(&[0x1B, on as u8], &[], 7))
    }

    /// Firmware okurken yuvayı 512, yazarken 256 baytla çarpar; tek sıradakiler sayfa kaydırılarak okunur.
    fn read_macro(&self, slot: u8) -> Res<Vec<u8>> {
        let mut raw = vec![];
        for page in 0..4 {
            raw.extend(self.get(&[0x8B, slot / 2, slot % 2 * 4 + page], false)?);
            if let Some(m) = macros::trim(&raw) {
                return Ok(m.to_vec());
            }
        }
        Ok(vec![]) // bitiş işareti yok: çalınabilir bir makro değil
    }

    pub fn read(&self) -> Res<State> {
        let profile = self.profile()?;
        let wide = |op| -> Res<Vec<u16>> {
            Ok(self.column(op, 4)?.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).collect())
        };
        let (press, lift, rt_press, rt_lift, dead) = (wide(0)?, wide(1)?, wide(2)?, wide(3)?, wide(6)?);
        let mode = self.column(7, 2)?;
        let keys = (0..SLOTS)
            .map(|i| Key {
                press: press[i],
                lift: lift[i],
                rt_press: rt_press[i],
                rt_lift: rt_lift[i],
                dead: dead[i],
                mode: mode[i],
            })
            .collect();
        let mut picture = vec![];
        for page in 0..6 {
            picture.extend(self.get(&[0x8C, PICTURE_SLOT, 0xFF, page], false)?);
        }
        let mut binds = vec![];
        for page in 0..8 {
            binds.extend(self.get(&[0x8A, profile, 0xFF, page], false)?);
        }
        Ok(State {
            profile,
            keys,
            light: self.light()?,
            picture: picture.chunks_exact(3).take(SLOTS).map(|c| [c[0], c[1], c[2]]).collect(),
            binds: binds.chunks_exact(4).take(SLOTS).map(|b| b.try_into().unwrap()).collect(),
            macros: (0..MACROS as u8).map(|m| self.read_macro(m)).collect::<Res<_>>()?,
        })
    }

    /// Yedekler, yalnızca farkları yazar, geri okuyup karşılaştırır.
    pub fn apply(&self, target: &State) -> Res<State> {
        target.check()?;
        let now = self.read()?;
        if now.profile != target.profile {
            return Err(t(
                "Klavyenin profili değişmiş; hiçbir şey yazılmadı. Profili yeniden seç.",
                "The keyboard is on another profile now; nothing was written. Pick the profile again.",
            ).into());
        }
        let changed: Vec<usize> = (0..MACROS).filter(|m| now.macros[*m] != target.macros[*m]).collect();
        if changed.iter().any(|m| target.macros[*m].len() > macros::MAX) {
            return Err(t("Makro klavyeye sığmıyor; hiçbir şey yazılmadı.", "A macro is too long for the keyboard; nothing was written.").into());
        }
        backup(&now)?;
        for p in key_packets(&now.keys, &target.keys) {
            self.send(&p)?;
        }
        sleep(FLASH_SETTLE);
        if now.picture != target.picture {
            for p in picture_packets(&target.picture) {
                self.send(&p)?;
            }
            sleep(FLASH_SETTLE);
        }
        if now.light != target.light {
            for p in light_packets(&target.light) {
                self.send(&p)?;
                sleep(LIGHT_SETTLE);
            }
        }
        // Önce makrolar: tuş, henüz yazılmamış bir makroya bağlanmasın.
        for m in changed {
            for p in macro_packets(m, &target.macros[m]) {
                self.send(&p)?;
            }
            sleep(FLASH_SETTLE);
        }
        for p in bind_packets(now.profile, &now.binds, &target.binds) {
            self.send(&p)?;
            sleep(FLASH_SETTLE);
        }
        let after = self.read()?;
        let same_keys = crate::layout::KEYS.iter().all(|k| after.keys[k.slot] == target.keys[k.slot] && after.binds[k.slot] == target.binds[k.slot]);
        if !same_keys || after.macros != target.macros || after.light != target.light || after.picture != target.picture {
            return Err(t(
                "Klavye bazı ayarları kabul etmedi. Yedeğe dönebilirsin.",
                "The keyboard did not accept some settings. You can restore the backup.",
            ).into());
        }
        Ok(after)
    }

    /// Klavyedeki şimdiki ayarları kullanıcının yedeği yapar; ilk yedeğe dokunmaz.
    pub fn save_backup(&self) -> Res<State> {
        let now = self.read()?;
        backup(&now)?;
        save(&backup_path(now.profile, false)?, &now)?;
        Ok(now)
    }

    pub fn restore(&self, first: bool) -> Res<State> {
        let path = backup_path(self.profile()?, first)?;
        let text = fs::read_to_string(&path).map_err(|_| t("Bu profil için henüz yedek yok.", "There is no backup for this profile yet.").to_string())?;
        let mut state: State = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", t("Yedek dosyası bozuk", "The backup file is damaged")))?;
        if state.binds.is_empty() || state.macros.is_empty() {
            let now = self.read()?; // eski sürümün yedeği: makrolar olduğu gibi kalır
            (state.binds, state.macros) = (now.binds, now.macros);
        }
        self.apply(&state)
    }
}

/// `first`: uygulamanın kendiliğinden aldığı ilk yedek; değilse Yedekle düğmesininki.
pub fn backup_path(profile: u8, first: bool) -> Res<PathBuf> {
    let home = std::env::home_dir().ok_or(t("Kullanıcı klasörü bulunamadı.", "The home folder was not found."))?;
    Ok(home.join("Kaisel Yedekleri").join(format!("profil-{}{}.json", profile + 1, if first { "" } else { "-yedek" })))
}

/// İlk hali saklar; var olan yedeğin üzerine yazmaz, yalnızca eski sürümde eksik kalan makroları ekler.
fn backup(state: &State) -> Res<()> {
    let path = backup_path(state.profile, true)?;
    if !path.exists() {
        return save(&path, state);
    }
    match fs::read_to_string(&path).ok().and_then(|s| serde_json::from_str::<State>(&s).ok()) {
        Some(old) if old.binds.is_empty() => {
            save(&path, &State { binds: state.binds.clone(), macros: state.macros.clone(), ..old })
        }
        _ => Ok(()),
    }
}

fn save(path: &Path, state: &State) -> Res<()> {
    let fail = |e: std::io::Error| format!("{}: {e}", t("Yedek alınamadı, hiçbir şey yazılmadı", "The backup failed, nothing was written"));
    fs::create_dir_all(path.parent().unwrap()).map_err(fail)?;
    let tmp = path.with_extension("tmp"); // yarım kalan yazma geçerli yedek sayılmasın
    fs::write(&tmp, serde_json::to_string_pretty(state).unwrap()).map_err(fail)?;
    fs::rename(tmp, path).map_err(fail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys() -> Vec<Key> {
        vec![Key { press: 400, lift: 400, rt_press: 60, rt_lift: 60, dead: 60, mode: 0 }; SLOTS]
    }

    #[test]
    fn checksum_matches_documented_example() {
        assert_eq!(packet(&[0xF7], &[], 7)[..9], [0xF7, 0, 0, 0, 0, 0, 0, 8, 0]);
    }

    #[test]
    fn only_changes_are_sent_and_last_one_commits() {
        assert!(key_packets(&keys(), &keys()).is_empty());
        let mut new = keys();
        new[8].press = 300;
        new[14].mode = 7 | RAPID_TRIGGER;
        let p = key_packets(&keys(), &new);
        assert_eq!(p.len(), 2);
        assert_eq!((&p[0][..5], &p[0][8..10]), (&[0x65, 0, 0, 8, 0][..], &300u16.to_le_bytes()[..]));
        assert_eq!((&p[1][..5], p[1][8]), (&[0x65, 7, 0, 14, 1][..], 0x87));
    }

    #[test]
    fn picture_fits_the_firmware_buffer() {
        let p = picture_packets(&[[1, 2, 3]; SLOTS]);
        assert_eq!(p.len(), 7);
        assert_eq!(p[6][..6], [0x0C, 4, 0xFF, 6, 42, 1]);
        assert!(p[..6].iter().all(|p| p[4] == 56 && p[5] == 0));
    }

    #[test]
    fn damaged_backup_values_are_rejected() {
        let light = Light { mode: 1, slowness: 0, brightness: 4, option: 8, rgb: [0; 3] };
        let good = State { profile: 0, keys: keys(), light, picture: vec![[0; 3]; SLOTS], binds: vec![[0; 4]; SLOTS], macros: vec![vec![]; MACROS] };
        assert!(good.check().is_ok());
        let mut bad = good.clone();
        bad.keys[8].press = 0;
        assert!(bad.check().is_err());
        let mut short = good.clone();
        short.picture.pop();
        assert!(short.check().is_err());
        let mut endless = good.clone();
        endless.macros[3] = vec![1, 0, 4, 0];
        assert!(endless.check().is_err());
        // 0.1.0'ın yedeğinde makro alanları yok; dosya yine de okunabilmeli.
        let mut old = serde_json::to_value(&good).unwrap();
        old.as_object_mut().unwrap().retain(|k, _| k != "binds" && k != "macros");
        assert!(serde_json::from_value::<State>(old).unwrap().binds.is_empty());
    }

    #[test]
    fn macros_are_always_sent_whole() {
        let p = macro_packets(15, &[1, 0, 4, 0x94, 4, 20]);
        assert_eq!(p.len(), 4);
        assert_eq!((&p[0][..5], &p[0][8..14]), (&[0x0B, 15, 0, 56, 0][..], &[1, 0, 4, 0x94, 4, 20][..]));
        assert_eq!(p[3][..5], [0x0B, 15, 3, 56, 1]);
        let (old, mut new) = (vec![[0; 4]; SLOTS], vec![[0; 4]; SLOTS]);
        new[88] = [MACRO_BIND, 2, 5, 0];
        let p = bind_packets(1, &old, &new);
        assert_eq!((p.len(), &p[0][..7], &p[0][8..12]), (1, &[0x0A, 1, 88, 0, 0, 1, 0][..], &[9, 2, 5, 0][..]));
    }

    #[test]
    fn turning_off_draws_a_dark_frame_first() {
        let on = Light { mode: 1, slowness: 1, brightness: 4, option: 8, rgb: [9, 8, 7] };
        assert_eq!(light_packets(&on), [light_packet(&on)]);
        let off = Light { mode: 0, ..on };
        let p = light_packets(&off);
        assert_eq!(p.len(), 2);
        assert_eq!((p[0][1], p[0][3]), (1, 0));
        assert_eq!(p[1], light_packet(&off));
    }

    #[test]
    fn live_report() {
        assert_eq!(parse_live(&[5, 0x1B, 0x90, 1, 8]), Some((8, 400)));
        assert_eq!(parse_live(&[5, 0x0F, 1, 0, 0]), None);
        assert_eq!(parse_live(&[5, 0x1B, 0, 0, 200]), None);
    }

    /// Gözle bakılır: üç farklı efektin her biri 4 sn yanar, sonra 5 sn tamamen sönmeli.
    #[test]
    #[ignore]
    fn hardware_lights_go_out() {
        let dev = Device::open(&HidApi::new().unwrap()).unwrap();
        let before = dev.read().unwrap();
        for (mode, option, rgb) in [(1, 8, [255, 0, 0]), (7, 8, [0, 255, 0]), (4, 7, [0, 0, 255])] {
            let mut t = before.clone();
            t.light = Light { mode, slowness: 1, brightness: 4, option, rgb };
            dev.apply(&t).unwrap();
            sleep(Duration::from_secs(4));
            t.light.mode = 0;
            dev.apply(&t).unwrap();
            sleep(Duration::from_secs(5));
        }
        dev.apply(&before).unwrap();
    }

    /// Bağlı klavyede çalışır ve her şeyi eski haline getirir:
    /// cargo test -- --ignored --nocapture
    #[test]
    #[ignore]
    fn hardware_roundtrip() {
        let dev = Device::open(&HidApi::new().unwrap()).unwrap();
        let before = dev.read().unwrap();
        for _ in 0..5 {
            assert_eq!(dev.read().unwrap(), before, "okuma kararsız");
        }
        backup(&before).unwrap();
        let mut t = before.clone();
        t.keys[85] = Key { press: 300, lift: 290, rt_press: 40, rt_lift: 50, dead: 40, mode: t.keys[85].mode ^ RAPID_TRIGGER };
        println!("tek tuş: {:?}", dev.apply(&t).map(|s| s.keys[85]));
        println!("geri: {:?}", dev.apply(&before).map(|s| s.keys[85]));
        let mut t = before.clone();
        t.light = Light { mode: 1, slowness: 2, brightness: 3, option: 8, rgb: [245, 197, 24] };
        println!("ışık: {:?}", dev.apply(&t).map(|s| s.light));
        println!("geri: {:?}", dev.apply(&before).map(|s| s.light));
        let mut t = before.clone();
        t.picture[8] = [245, 197, 24];
        println!("tuş rengi: {:?}", dev.apply(&t).map(|s| s.picture[8]));
        println!("geri: {:?}", dev.apply(&before).map(|s| s.picture[8]));
        let mut t = before.clone();
        let steps = [(4, true), (4, false)].map(|(code, down)| macros::Step { code, down, delay: 300 });
        t.macros[5] = macros::encode(2, &steps).unwrap();
        t.binds[88] = [MACRO_BIND, 0, 5, 0];
        println!("makro: {:?}", dev.apply(&t).map(|s| (s.macros[5].clone(), s.binds[88])));
        println!("geri: {:?}", dev.apply(&before).map(|s| (s.macros[5].clone(), s.binds[88])));
        assert_eq!(dev.read().unwrap(), before);
    }
}
