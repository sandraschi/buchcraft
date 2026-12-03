---
created: 2026-12-03T23:41:00+01:00
agent: agy
model: gemini-4
status: done
tags: [buchcraft, rust, handover, craft-biz, portfolio-audit]
pinned_head: 8115faa
pinned_dirty: 0
---

## What's happening right now
BuchCraft is at v0.2.1 (published on GitHub Releases 2026-11-13) with a 4-crate pure-Rust workspace (`buchcraft-store`, `buchcraft-core`, `buchcraft-mcp`, `buchcraft-app`), 27 MCP tools, GoBD/BAO retention lock + legal hold GUI, embeddable `buchcraft-app` library for SMBCraft, and full Windows packaging (NSIS setup.exe, portable zip, plain binaries, `.mcpb`, SHA256SUMS). README.md and docs/PRD.md have just been synced to match as-shipped reality.

## Last concrete action
- Audited `Cargo.toml` (v0.2.1), `docs/TOOLS.md` (27 tools), `CHANGELOG.md`, `installer/`, `mcpb/`, and GitHub release `v0.2.1`.
- Updated `README.md` and `docs/PRD.md` in commit `8115faa` (corrected stale 22-tool count to 27, documented retention lock/legal hold, embeddable `buchcraft-app` lib, and shipped NSIS + `.mcpb` release assets).

## Next step
Verify the bank CSV importer against a real Erste George export, or proceed with DATEV CSV/SKR03-04 handoff (Ticket 2) per `docs/PRD.md`.

## Blockers
None.

## Open items from earlier handovers
None (first dated handover in this repository).

## Context the next agent needs
- **Replaces:** Bookkeeping module of BMD NTCS, RZL, DATEV, or sevDesk for a small Austrian business (doppelte Buchhaltung on EKR chart, integer cents, SQLite WAL with immutability triggers, Storno-only corrections, engine-computed VAT splits, U30 pre-fill).
- **Deliberate boundaries (not missing features):** No FinanzOnline filing, no RKSV/Registrierkasse, no payroll, no UGB balance sheet layout (Saldenliste only), EUR only; agents never book directly from external input (drafts require human approval).
- **Known honest gaps:** DATEV handoff (Ticket 2), byte-identical e-invoice vault (Ticket 3), Verfahrensdokumentation/Z1-Z3 bundle (Ticket 4), real George CSV verification, CAMT.053 import, and egui_kittest golden snapshots are not built yet.
- **Cross-app bus:** Consumes `asset.depreciation_due` from `assetcraft` into drafts (verified end-to-end).
