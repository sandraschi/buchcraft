# buchcraft PRD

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

## Today (v0.2.0 + retention Ticket 1)

- Ledger on SQLite WAL with immutability triggers; entries balance to the cent; the engine writes all tax lines; Storno with two-way links; month close.
- Retention lock: `retention_until` per entry (DE 8y/10y, AT 7y/22y, UK 6y, US 3y via `company_country`), `legal_hold` with append-only audit table, `RETENTION_LOCKED` errors; 4 MCP tools + `retention` CLI verbs.
- EKR seed chart with tax keys (V20/V10/V13/U20/U10/U13/IG) and U30 Kennzahlen.
- Bank CSV import (Erste George layouts), dedup, booking of bank lines.
- Drafts inbox fed by the craft-biz bus (`asset.depreciation_due`), verified end to end with assetcraft.
- 22 MCP tools ([TOOLS.md](TOOLS.md), generated and test-checked), CLI, egui app with 8 views (De/En, light/dark, screenshot mode).

## Boundaries

- No FinanzOnline submission, no RKSV / Registrierkasse, no payroll, no UGB balance sheet layout (Saldenliste only), EUR only.
- Agents never book directly from external input: drafts need human approval.
- Not a replacement for the Steuerberater's review.

## Gaps (honest)

- Retention GUI surface not built: no lock icon or retention view in the egui app (status/hold/release exist on CLI + MCP only).
- DATEV handoff not built (Ticket 2): no DATEVcsv/SKR03-04 export, USt-VA worksheet only as U30 pre-fill.
- Original-format e-invoice vault not built (Ticket 3): no byte-identical XRechnung/ZUGFeRD archive with hash verify.
- Verfahrensdokumentation generator + Z1/Z2/Z3 audit bundle not built (Ticket 4).
- Bank CSV aliases not verified against a real George export.
- EKR seed account numbers need a Steuerberater check.
- CAMT.053 import not built.
- No golden-snapshot GUI tests, no democraft recipes, no installer yet.
- Synthetic data only.

## Next

1. Verify the bank importer with one real George export.
2. egui_kittest snapshots for the 8 views; right-align amount columns.
3. Steuerberater review of the seed chart and U30 mapping.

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
