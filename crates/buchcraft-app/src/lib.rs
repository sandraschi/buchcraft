//! `buchcraft-app`: embeddable BuchCraft bookkeeping library surface.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod app;
mod chat_dock;
mod settings_view;

pub use app::{BuchApp, MonthSel, Shot, View};

use buchcraft_core::{dispatch, Command, Confinement, Ctx};
use buchcraft_store::Ledger;
use craft_biz::bus::Bus;
use std::path::PathBuf;
use std::sync::LazyLock;

/// BuchCraft's German catalog (English is the key; craft-i18n format).
static DE: LazyLock<craft_biz_ui::catalog::Catalog> =
    LazyLock::new(|| craft_biz_ui::catalog::Catalog::german(include_str!("../i18n/de.tsv")));

/// `en` in the selected language.
pub(crate) fn tr(en: &'static str) -> &'static str {
    DE.tr(en)
}

/// `en` in the selected language with its `{name}` placeholders filled.
pub(crate) fn trf(en: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    DE.trf(en, args)
}

pub fn default_db() -> PathBuf {
    if let Ok(p) = std::env::var("BUCHCRAFT_DB") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    let base = std::env::var("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("buchcraft").join("buchcraft.db")
}

pub fn open(db_path: PathBuf) -> Result<BuchApp, String> {
    if let Some(parent) = db_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let ledger = Ledger::open(&db_path)
        .map_err(|e| format!("Failed to open buchcraft DB at {}: {e}", db_path.display()))?;
    let mut ctx = Ctx {
        ledger,
        confinement: Confinement(None),
        bus: Bus::new(Bus::default_root()),
    };
    let status = dispatch(&mut ctx, Command::Status).ok();
    let empty = status
        .as_ref()
        .and_then(|v| v["entries"].as_u64())
        .unwrap_or(0)
        == 0;
    if empty {
        let _ = dispatch(&mut ctx, Command::DemoSeed);
    }
    Ok(BuchApp::new(ctx, db_path.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn german_catalog_is_clean_and_covers_every_looked_up_text() -> Result<(), String> {
        if !DE.problems().is_empty() {
            return Err(format!("de.tsv: {:?}", DE.problems()));
        }
        let mut missing = Vec::new();
        for code in [
            include_str!("chat_dock.rs"),
            include_str!("settings_view.rs"),
        ] {
            let code = code.split("#[cfg(test)]").next().unwrap_or(code);
            for call in ["tr(\"", "trf(\""] {
                for (i, _) in code.match_indices(call) {
                    // `push_str("` and the like end in `tr("` too: skip them.
                    let before = code[..i].chars().next_back();
                    if before.is_some_and(|c| c.is_alphanumeric() || c == '_') {
                        continue;
                    }
                    let rest = &code[i + call.len()..];
                    let Some(end) = rest.find('"') else { continue };
                    let en = &rest[..end];
                    if !DE.has(en) {
                        missing.push(en.to_string());
                    }
                }
            }
        }
        if missing.is_empty() {
            Ok(())
        } else {
            Err(format!("no German for: {missing:?}"))
        }
    }
}
