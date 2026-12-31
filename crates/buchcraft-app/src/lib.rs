//! `buchcraft-app`: embeddable BuchCraft bookkeeping library surface.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod app;
mod chat_dock;
pub mod i18n;
mod settings_view;

pub use app::{BuchApp, MonthSel, Shot, View};

use buchcraft_core::{dispatch, Command, Confinement, Ctx};
use buchcraft_store::Ledger;
use craft_biz::bus::Bus;
use std::path::PathBuf;

/// `en` in the active language.
pub(crate) fn tr(en: &str) -> String {
    i18n::t(en)
}

/// `en` in the active language with its `{name}` placeholders filled.
pub(crate) fn trf(en: &str, args: &[(&str, &dyn std::fmt::Display)]) -> String {
    i18n::tf(en, args)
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
