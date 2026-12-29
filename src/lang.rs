//! Arayüz dili: seçilmediyse bilgisayarın dili.
use crate::startup;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn t(tr: &'static str, en: &'static str) -> &'static str {
    if english() { en } else { tr }
}

pub fn english() -> bool {
    ENGLISH.load(Relaxed)
}

pub fn load() {
    let lang = startup::saved_language().or_else(sys_locale::get_locale).unwrap_or_default();
    ENGLISH.store(is_english(&lang), Relaxed);
}

/// Türkçe olmayan her bilgisayarda İngilizce.
fn is_english(lang: &str) -> bool {
    !lang.to_ascii_lowercase().starts_with("tr")
}

pub fn choose(english: bool) -> Result<(), String> {
    ENGLISH.store(english, Relaxed);
    startup::save_language(if english { "en" } else { "tr" })
        .ok_or_else(|| t("Dil seçimi kaydedilemedi.", "The language choice could not be saved.").into())
}

#[test]
fn only_turkish_computers_start_in_turkish() {
    for (lang, english) in [("tr", false), ("tr-TR", false), ("en", true), ("de-DE", true), ("", true)] {
        assert_eq!(is_english(lang), english, "{lang}");
    }
}
