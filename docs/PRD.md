# buchcraft PRD

## Part 1: What BuchCraft Is (For Founders & Friends)

If you run a small limited liability company in Austria (such as a Gesellschaft mit beschraenkter Haftung, or GmbH), you are legally required to keep proper double-entry books - every euro has to balance across accounts, bank statements have to match receipts, and Value-Added Tax reports come due like clockwork. Most small founders either drown in spreadsheets or pay for bloated cloud accounting suites they barely understand.

**BuchCraft** is your calm, local-first bookkeeping desk. It lives on your own computer, speaks proper Austrian double-entry bookkeeping using the standard national chart of accounts, imports your bank statements, helps you match receipts to transactions, and prepares clean figures for your tax advisor.

Everything stays transparent and auditable: you can see every journal entry, correct mistakes properly with reversing entries instead of silently erasing history, and export clean packages for your accountant.

**What BuchCraft deliberately does not do:** It does not submit filings directly to the Austrian tax office (FinanzOnline) behind your back, and it does not replace a licensed tax advisor (Steuerberater). It keeps your books clean, balanced, and ready to hand over.

---

## Part 2: Engineering & Acceptance Specification

## What it is

Austrian double-entry bookkeeping (Einnahmen-Ausgaben is not the model; this is doppelte Buchhaltung on the EKR chart) for a small business, local-first. Pure Rust, ArtCraft pattern: one engine, CLI + MCP + egui window. The hub of the back-office craft suite (`BACKOFFICE_CRAFT_SUITE.md`, section 4.1).

## Users

- The owner or bookkeeper doing monthly books and the UVA pre-fill.
- Agents over MCP: propose accounts and tax keys for unmatched bank lines, prepare drafts; a human approves before anything is booked.
- The Steuerberater receives the Saldenliste and journal export.

## Jobs

1. Book correctly and immutably, with VAT computed by the engine.
2. Get bank lines in and matched without retyping.
3. Produce U30 figures, Saldenliste and Kontoblatt at month end.
4. Accept bookings proposed by other craft apps (AfA from assetcraft) as drafts.

## Today (v0.2.1 + retention Ticket 1 + embeddable app lib)

- Ledger on SQLite WAL (`rusqlite 0.43`) with immutability triggers; entries balance to the cent; the engine writes all tax lines; Storno with two-way links; month close.
- Retention lock: `retention_until` per entry (DE 8y/10y, AT 7y/22y, UK 6y, US 3y via `company_country`), `legal_hold` with append-only audit table, `RETENTION_LOCKED` errors; 4 MCP tools + `retention` CLI verbs + GUI hold/release dialog.
- EKR seed chart with tax keys (V20/V10/V13/U20/U10/U13/IG) and U30 Kennzahlen.
- Bank CSV import (Erste George layouts), dedup, booking of bank lines.
- Drafts inbox fed by the craft-biz bus (`asset.depreciation_due`), verified end to end with assetcraft.
- 27 MCP tools ([TOOLS.md](TOOLS.md), generated and test-checked, including `buch_skill_read`), CLI, egui app with 8 views + File/Edit/View/Window/Help menu bar (De/En, light/dark, screenshot mode) and embeddable `buchcraft-app` library for SMBCraft.
- Shipped release `v0.2.1` on GitHub with NSIS installer (`buchcraft-0.2.1-setup.exe`), portable zip, plain binaries, `.mcpb` bundle, and `SHA256SUMS.txt`.

## Boundaries

- No FinanzOnline submission, no RKSV / Registrierkasse, no payroll, no UGB balance sheet layout (Saldenliste only), EUR only.
- Agents never book directly from external input: drafts need human approval, and `buch_draft_approve` is refused over MCP.
- Not a replacement for the Steuerberater's review.

## Gaps (honest)

- DATEV handoff not built (Ticket 2): no DATEVcsv/SKR03-04 export, USt-VA worksheet only as U30 pre-fill.
- Original-format e-invoice vault not built (Ticket 3): no byte-identical XRechnung/ZUGFeRD archive with hash verify.
- Verfahrensdokumentation generator + Z1/Z2/Z3 audit bundle not built (Ticket 4).
- Bank CSV aliases not verified against a real George export.
- EKR seed account numbers need a Steuerberater check.
- CAMT.053 import not built.
- No golden-snapshot GUI tests or democraft recipes yet.
- Synthetic data only.
- No shareholder accounts or Verrechnungskonto watch: § 8 Abs. 2a KStG (deemed distribution above EUR 50,000 at the Stichtag, fiscal years ending from 2027) is not tracked. The EKR seed has no shareholder receivable. Design: [VERRECHNUNGSKONTO.md](VERRECHNUNGSKONTO.md).

## Next

1. Verify the bank importer with one real George export.
2. egui_kittest snapshots for the 8 views; right-align amount columns.
3. Steuerberater review of the seed chart and U30 mapping.
4. Verrechnungskonto watch (§ 8 Abs. 2a KStG), in order: `gvk status` and the window view on top of the `craft_biz::gvk` rule pack; then the loan register fed by contractcraft's `loan.executed`, interest and reclassification drafts, and the Steuerberater worksheet; `gvk assess` after the first real closing. Companies with a fiscal year ending 31.1. are already in scope for 31.1.2027, so the status view comes first. Design: [VERRECHNUNGSKONTO.md](VERRECHNUNGSKONTO.md) and the suite spec `specs/2026-12-14-gesellschafter-verrechnungskonto-design.md` in mcp-central-docs.

## UI/UX Architecture & Menu Bar Standard

In accordance with [`CRAFT_MENU_BAR_STANDARD.md`](../../mcp-central-docs/standards/rust-artcraft/CRAFT_MENU_BAR_STANDARD.md):
- **Pattern 2 (Viewport-Centric Craft Workstation):** Persistent double-entry journal matrix and ledger account viewport with EKR chart navigation. Top quick button row acts as accelerators into the `View` menu. To add a new booking view or tax report:
  1. Register a visibility toggle in the `View` or `Window` menu.
  2. Add an entry in the sidebar Account / Filter toolbox.
  3. Wire the action directly into the universal `Command::dispatch` bus.
- **Top Menu Bar Hierarchy:**
  - `File`: New Ledger (`Ctrl+N`), Open Ledger (`Ctrl+O`), Open Recent ▸, Save (`Ctrl+S`), Export Saldenliste / Journal / U30 (`Ctrl+E`), Close Ledger (`Ctrl+W`), Quit (`Ctrl+Q`).
  - `Edit`: Undo (`Ctrl+Z`), Redo (`Ctrl+Y`), Cut, Copy, Paste, Select All, Preferences (`Ctrl+,`).
  - `View`: Journal Table, Account Sheets (Kontoblätter), Saldenliste, UVA / U30 Cockpit, Drafts Inbox, Theme (`Dark`/`Light`).
  - `Insert`: Add Journal Entry (`Ctrl+Shift+J`), Add Account, Import Bank CSV, Ingest Asset Draft.
  - `Modify`: Storno Booking, Edit Account Name, Adjust Tax Keys, Reconcile Bank Lines.
  - `Commands`: Calculate UVA Kennzahlen, Close Month, Audit Ledger Invariants, Backup Database.
  - `Window`: Reset Layout, Journal Viewport, Account Inspector, Cross-App Bus Signals.
  - `Help` (Mandatory 5-Dialog Suite): `Command Palette...` (`Ctrl+K`), `Keyboard Shortcuts...` (`F1`), `Project Files & Docs...`, `Licenses & Notices...`, `About BuchCraft`.
- **Behavioral Mechanics:** Smooth `switch_on_hover` between top-level menus, zero-unsafe immediate-mode rendering, and headless `--smoke` parity.
