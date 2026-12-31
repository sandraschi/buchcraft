# buchcraft

## Screenshots, Demo Videos & Walkthroughs

> **Under Construction:** Demo videos and interactive walkthroughs are currently under construction. Screenshots: see [Desktop app](#desktop-app).

![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)
![Rust 1.90+](https://img.shields.io/badge/rust-1.90%2B-orange?logo=rust)
![MCP stdio](https://img.shields.io/badge/MCP-stdio-purple)
![ArtCraft harness](https://img.shields.io/badge/ArtCraft-harness-green)

Austrian double-entry bookkeeping as a local-first craft app. Pure Rust,
SQLite (WAL), one binary that is both a CLI and an MCP server. Part of the
back-office craft suite (plan: `mcp-central-docs/projects/craft-fleet-expansion/BACKOFFICE_CRAFT_SUITE.md`).

Replaces the bookkeeping part of BMD NTCS, RZL, DATEV or sevDesk for a small
Austrian business. Does **not** file anything with FinanzOnline, is not a
Registrierkasse (RKSV) and does no payroll.

- How to use it day to day: [HELP.md](HELP.md)
- What it is for and where it stops: [docs/PRD.md](docs/PRD.md)
- Every MCP tool: [docs/TOOLS.md](docs/TOOLS.md) (generated, checked by a test)
- Changes: [CHANGELOG.md](CHANGELOG.md)
- Planned: Verrechnungskonto watch for § 8 Abs. 2a KStG: [docs/VERRECHNUNGSKONTO.md](docs/VERRECHNUNGSKONTO.md)

## Install

Tell Claude, Cursor, Antigravity, or OpenCode: **Install buchcraft from github sandraschi.**

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\install-craft.ps1
```

Installs the Windows app and the CLI (Start Menu shortcut, CLI on the user PATH). `-RegisterClients` also registers the MCP exe with the IDEs that are installed. `-Clients cursor,claude-desktop` limits that list. `-Mcpb` installs the Claude Desktop extension bundle.

## Features in v0.4.0

| Feature | State |
|---|---|
| EKR chart (seed + own accounts) | Implemented. Seed numbers are a starting point; check them against your Steuerberater's chart. |
| Balanced entries, integer cents | Implemented. Sum of lines must be exactly zero. |
| VAT keys U20/U10/U13/V20/V10/V13/IGE20, RC20 (reverse charge on services from abroad), IGL, EXP, KU, NSTB | Partial. You book NET lines with a key; the engine adds the tax line. You cannot book VAT twice. Import VAT has no key yet. |
| Immutability + Storno | Implemented. SQLite triggers block UPDATE/DELETE on booked rows; corrections are linked Storno entries. |
| Month close | Implemented. Bookings dated in a closed month are refused. |
| Saldenliste, Kontoblatt, journal | Implemented. |
| U30 pre-fill (KZ 000/006/022/029/060/065/070/072/095) | Implemented: computed from booked entries. Not a filing. |
| Bank CSV import | Partial. Parser with German/English header aliases, dedup on re-import. **Not yet verified against a real George export.** |
| Drafts from other craft apps (bus) | Implemented for `asset.depreciation_due`, verified end to end with assetcraft (`afa --emit` -> draft -> approve -> booked). Drafts book only on approval. |
| Retention lock & legal hold (GoBD/BAO) | Implemented. Per-entry `retention_until` (DE 8y/10y, AT 7y/22y, UK 6y, US 3y), append-only legal hold audit table, `RETENTION_LOCKED` guards, journal `[Sperre]`/`[hold]` dialog. |
| Demo company | Implemented. Labelled demo (`demo: true` everywhere), only on an empty ledger. |
| Desktop app (egui) + embeddable lib | Implemented: overview with KPIs and 6-month chart, bank inbox (pick account + tax key, book), gross booking form with live net/tax preview, journal with Storno and retention hold/release dialog, Saldenliste, Kontoblatt, U30 with month close, drafts, File/Edit/View/Window/Help menu bar. Seven languages (all but English and German machine translated; menu bar English or German only), light/dark. Also exposes `buchcraft-app` as an embeddable library for SMBCraft. No egui_kittest golden snapshots yet. |
| Packaging & distribution | Implemented: NSIS installer (`buchcraft-0.4.0-setup.exe`), portable zip, plain binaries (`buchcraft-app.exe`, `buchcraft.exe`), `.mcpb` bundle (`buchcraft-v0.4.0.mcpb`), and `SHA256SUMS.txt` published in GitHub Releases. |
| Gesellschafter-Verrechnungskonto watch | Planned, see below. |

## Planned: Gesellschafter-Verrechnungskonto watch (not built)

From fiscal years ending in 2027, Austrian law (§ 8 Abs. 2a KStG, Budgetbegleitgesetz 2027-2028)
treats a GmbH's open receivable against a shareholder who is a natural person as distributed, to the
extent it exceeds EUR 50,000 at the Bilanzstichtag; 27.5 % KESt follows. The fix (settle, or convert
into a fremdueblich loan) has to happen by the Stichtag, so it is easy to miss until the closing.

buchcraft is the hub for this in the suite: per-shareholder accounts, live exposure and forecast,
a loan register fed by contractcraft, interest and reclassification drafts, and a Steuerberater
worksheet. Warnings go to SMBCraft and taskcraft over the bus. Not tax advice; nothing is booked
without approval. Details: [docs/VERRECHNUNGSKONTO.md](docs/VERRECHNUNGSKONTO.md). Suite design:
`mcp-central-docs/projects/craft-fleet-expansion/specs/2026-12-14-gesellschafter-verrechnungskonto-design.md`.

## Desktop app

```powershell
.\start.bat                       # builds and opens the window
buchcraft-app --db .\demo.db --lang de --view bank
buchcraft-app --smoke             # headless status check, no window
buchcraft-app --view u30 --screenshot u30.png   # render one PNG and exit
```

![Overview](docs/screenshots/overview.png)
![Bank inbox](docs/screenshots/bank.png)
![U30](docs/screenshots/u30.png)

## Quick start

```powershell
cargo build --release
$b = ".\target\release\buchcraft.exe"   # or D:\Dev\cargo-target\release
& $b --db .\demo.db demo-seed
& $b --db .\demo.db u30 2026-10
& $b --db .\demo.db balance --from 01.10.2026 --to 31.10.2026
& $b --db .\demo.db bank unmatched
& $b --db .\demo.db accounts add 7300 "Reisekosten" --kind expense --tax-key V10
& $b --db .\demo.db bank book 3 --account 7300 --tax-key V10
```

Add `--json` to any verb for machine output. Default database:
`$env:BUCHCRAFT_DB` or `%LOCALAPPDATA%\buchcraft\buchcraft.db`.

## Who uses it, for what

| User | Prompt to their agent | Tools that run |
|---|---|---|
| Sole trader (e.U.) | "Import my George export and suggest accounts for the unbooked lines" | `buch_bank_import`, `buch_bank_unmatched`, `buch_bank_book` |
| Small GmbH office | "What is our VAT payable for October?" | `buch_u30` |
| Bookkeeper | "Reverse invoice AR-2026-0002, wrong amount, then rebook it" | `buch_entry_reverse`, `buch_entry_book` |
| Steuerberater hand-off | "Export the October journal as CSV for the tax adviser" | `buch_export_csv` |
| assetcraft user | "Prepare this year's depreciation so I can approve it" | `buch_inbox_drain`, `buch_drafts` |

## MCP

```json
{
  "mcpServers": {
    "buchcraft": {
      "command": "D:\\Dev\\cargo-target\\release\\buchcraft.exe",
      "args": ["mcp", "--allow-path", "D:\\Books"]
    }
  }
}
```

File tools (`buch_bank_import`, `buch_export_csv`) only work inside
`--allow-path` directories in MCP mode. 27 tools, listed in [docs/TOOLS.md](docs/TOOLS.md) (`buchcraft tools --markdown`), including retention lock tools and `buch_skill_read`. Amounts in tool arguments are DE strings (`"1.200,00"`) or integer
`*_cents`; floats are refused.

## Gates

`just ci` = clippy `-D warnings` (unwrap/expect/panic denied), tests, fmt.
v0.4.0: 45 tests (including the docs/TOOLS.md sync test), live MCP stdio probe verified (stdout pure JSON-RPC). `just docs` regenerates docs/TOOLS.md.
