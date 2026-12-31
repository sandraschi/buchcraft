//! Embedded 7-locale i18n catalog for BuchCraft (`buchcraft-app`).
//!
//! Supports all 7 fleet locales (`en`, `de`, `fr`, `es`, `ja`, `ko`, `zh`)
//! plus `en-XA` and `ar-XB` pseudolocales via compile-time embedded TSVs.

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::LazyLock;

const EN_TSV: &str = include_str!("../i18n/en.tsv");
const DE_TSV: &str = include_str!("../i18n/de.tsv");
const FR_TSV: &str = include_str!("../i18n/fr.tsv");
const ES_TSV: &str = include_str!("../i18n/es.tsv");
const JA_TSV: &str = include_str!("../i18n/ja.tsv");
const KO_TSV: &str = include_str!("../i18n/ko.tsv");
const ZH_TSV: &str = include_str!("../i18n/zh.tsv");
const EN_XA_TSV: &str = include_str!("../i18n/en-XA.tsv");
const AR_XB_TSV: &str = include_str!("../i18n/ar-XB.tsv");

const ALL_CATALOGS: [(&str, &str); 9] = [
    ("en", EN_TSV),
    ("de", DE_TSV),
    ("fr", FR_TSV),
    ("es", ES_TSV),
    ("ja", JA_TSV),
    ("ko", KO_TSV),
    ("zh", ZH_TSV),
    ("en-XA", EN_XA_TSV),
    ("ar-XB", AR_XB_TSV),
];

const LOCALE_CODES: [&str; 9] = ["en", "de", "fr", "es", "ja", "ko", "zh", "en-XA", "ar-XB"];
static ACTIVE_LOCALE_IDX: AtomicUsize = AtomicUsize::new(0);

fn unescape_tsv(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

static SOURCE_TABLES: LazyLock<HashMap<&'static str, HashMap<String, String>>> =
    LazyLock::new(|| {
        let mut tables = HashMap::new();
        for (code, raw) in ALL_CATALOGS {
            let mut map = HashMap::new();
            for line in raw.lines() {
                if line.trim().is_empty() || line.starts_with('#') {
                    continue;
                }
                let mut parts = line.splitn(3, '\t');
                if let (Some(""), Some(src), Some(dst)) = (parts.next(), parts.next(), parts.next())
                {
                    map.insert(unescape_tsv(src), unescape_tsv(dst));
                }
            }
            tables.insert(code, map);
        }
        tables
    });

/// Set the active UI locale for frame-scoped `t(...)` / `tf(...)` lookups.
pub fn set_active(code: &str) {
    let idx = LOCALE_CODES
        .iter()
        .position(|c| c.eq_ignore_ascii_case(code))
        .unwrap_or(0);
    ACTIVE_LOCALE_IDX.store(idx, Ordering::Relaxed);
}

/// Return the currently active UI locale code.
#[must_use]
pub fn active_code() -> &'static str {
    let idx = ACTIVE_LOCALE_IDX.load(Ordering::Relaxed);
    LOCALE_CODES.get(idx).copied().unwrap_or("en")
}

/// Translate an English source string in the active locale, falling back to `source`.
#[must_use]
pub fn t(source: &str) -> String {
    let code = active_code();
    if let Some(table) = SOURCE_TABLES.get(code) {
        if let Some(translated) = table.get(source) {
            return translated.clone();
        }
    }
    source.to_string()
}

/// Translate an English source string and fill `{name}` placeholders.
#[must_use]
pub fn tf(source: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    let mut out = t(source);
    for (k, v) in args {
        let needle = format!("{{{k}}}");
        out = out.replace(&needle, &v.to_string());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    fn parse_tsv(raw: &str) -> BTreeMap<String, String> {
        let mut sources = BTreeMap::new();
        for line in raw.lines() {
            if line.trim().is_empty() || line.starts_with('#') {
                continue;
            }
            let mut parts = line.splitn(3, '\t');
            if let (Some(""), Some(src), Some(dst)) = (parts.next(), parts.next(), parts.next()) {
                sources.insert(unescape_tsv(src), unescape_tsv(dst));
            }
        }
        sources
    }

    fn extract_placeholders(s: &str) -> Vec<String> {
        let mut out = Vec::new();
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] == b'{' {
                if let Some(rel_end) = s[i + 1..].find('}') {
                    let inner = &s[i + 1..i + 1 + rel_end];
                    if !inner.is_empty()
                        && inner
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
                    {
                        out.push(inner.to_string());
                    }
                    i += rel_end + 2;
                    continue;
                }
            }
            i += 1;
        }
        out.sort();
        out
    }

    fn has_cjk(s: &str) -> bool {
        s.chars().any(|c| {
            ('\u{3040}'..='\u{30FF}').contains(&c)
                || ('\u{4E00}'..='\u{9FFF}').contains(&c)
                || ('\u{3400}'..='\u{4DBF}').contains(&c)
        })
    }

    fn has_hangul(s: &str) -> bool {
        s.chars().any(|c| {
            ('\u{AC00}'..='\u{D7AF}').contains(&c) || ('\u{1100}'..='\u{11FF}').contains(&c)
        })
    }

    #[test]
    fn key_parity_across_all_nine_catalogs() {
        let en = parse_tsv(EN_TSV);
        assert!(
            en.len() >= 100,
            "en.tsv must contain all UI strings, found {}",
            en.len()
        );
        for (code, raw) in ALL_CATALOGS {
            let map = parse_tsv(raw);
            assert_eq!(
                map.len(),
                en.len(),
                "locale {code} has {} keys, expected {}",
                map.len(),
                en.len()
            );
            for key in en.keys() {
                assert!(
                    map.contains_key(key),
                    "locale {code} missing source key '{key}'"
                );
            }
        }
    }

    #[test]
    fn native_cjk_and_hangul_scripts_in_ja_ko_zh() {
        let en = parse_tsv(EN_TSV);
        let prose_keys: Vec<&String> = en.keys().filter(|k| k.len() >= 15).collect();
        assert!(!prose_keys.is_empty());

        for (code, raw) in [("ja", JA_TSV), ("zh", ZH_TSV)] {
            let map = parse_tsv(raw);
            for key in &prose_keys {
                let val = map.get(*key).map(String::as_str).unwrap_or("");
                assert!(
                    has_cjk(val),
                    "locale {code} prose for '{key}' lacks CJK script: '{val}'"
                );
            }
        }

        let ko = parse_tsv(KO_TSV);
        for key in &prose_keys {
            let val = ko.get(*key).map(String::as_str).unwrap_or("");
            assert!(
                has_hangul(val),
                "locale ko prose for '{key}' lacks Hangul script: '{val}'"
            );
        }
    }

    #[test]
    fn european_locales_have_distinct_translations() {
        let en = parse_tsv(EN_TSV);
        let prose_keys: Vec<&String> = en.keys().filter(|k| k.len() >= 15).collect();
        assert!(!prose_keys.is_empty());

        for (code, raw) in [("de", DE_TSV), ("fr", FR_TSV), ("es", ES_TSV)] {
            let map = parse_tsv(raw);
            let mut identical = 0usize;
            for key in &prose_keys {
                let val = map.get(*key).map(String::as_str).unwrap_or("");
                if val == key.as_str() {
                    identical += 1;
                }
            }
            assert_eq!(
                identical, 0,
                "locale {code} has {identical} untranslated prose strings identical to English"
            );
        }
    }

    #[test]
    fn placeholders_match_and_zero_em_dashes() {
        let en = parse_tsv(EN_TSV);
        for (code, raw) in ALL_CATALOGS {
            assert!(
                !raw.contains('\u{2014}'),
                "locale {code} contains forbidden em dash (U+2014)"
            );
            let map = parse_tsv(raw);
            for (src, en_val) in &en {
                if let Some(other_val) = map.get(src) {
                    assert_eq!(
                        extract_placeholders(en_val),
                        extract_placeholders(other_val),
                        "placeholder mismatch in {code} for '{src}'"
                    );
                }
            }
        }
    }

    #[test]
    fn active_locale_switches_and_formats() {
        set_active("ja");
        assert_eq!(active_code(), "ja");
        assert!(has_cjk(&t("Trial balance")));
        let formatted = tf("ONLINE ({n} models)", &[("n", &3)]);
        assert!(formatted.contains('3') && has_cjk(&formatted));

        set_active("de");
        assert_eq!(t("Trial balance"), "Saldenliste");

        set_active("en");
        assert_eq!(active_code(), "en");
        assert_eq!(t("Trial balance"), "Trial balance");
    }
}
