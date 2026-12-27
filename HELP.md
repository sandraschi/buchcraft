# BuchCraft Help

## Get Started

BuchCraft keeps Austrian double-entry books (EKR chart) for a small business, on your own
computer. It does not file anything with FinanzOnline, is not a Registrierkasse and does no
payroll.

### First steps

1. **Start it** with `start.bat` (or run `buchcraft-app`).
2. **Look around with demo data** (Load demo company in an empty ledger, or
   `buchcraft demo-seed`), or seed the real EKR chart (`buchcraft accounts seed`).
3. **Book a first entry** with New entry (gross): date, Belegkreis, account, contra account,
   gross amount and tax key.
4. **Import a bank statement** (Erste George CSV) and book the open lines.
5. **At month end** read the trial balance and the U30 pre-fill, then close the month.

## Functions

- **Booking**: net lines with a tax key, VAT added by BuchCraft; gross one-liners; entries as
  JSON.
- **Belegkreise** AR, ER, BK, KA, SO with Belegnummern per year and Kreis.
- **Storno** instead of editing: reversals that point at the original.
- **Bank import** (Erste George CSV), unmatched lines, booking from the bank inbox.
- **Drafts from other apps** (AssetCraft AfA, SMBCraft expenses) that a person approves.
- **Month end**: journal, Saldenliste, Kontoblatt, U30 pre-fill, CSV export, month close.
- **Retention** holds on entries. Agents over MCP can set a deletion ban, but only a person can lift one.
- **BuchCraft advisor**: a chat that can call BuchCraft's tools after you allow it.

## Usage (GUI, CLI & MCP)

### In the window

The window shows the same data as the CLI in 8 views. The Overview shows the bank balance
(2800), revenue, expenses and VAT payable for the month, open bank lines and open drafts.

### CLI

```powershell
buchcraft gross --date 05.11.2026 --kreis ER --account 7600 --contra 2800 --gross "120,00" --tax-key V20 "Bueromaterial"
buchcraft bank unmatched
buchcraft balance --from 01.01.2026 --to 30.11.2026
```

Add `--json` for machine-readable output. The Reference below has every task with an example.

### MCP

`buchcraft mcp` serves every command as a tool (`buch_entry_book_gross`, `buch_bank_unmatched`,
`buch_u30` and the rest; full list in `docs/TOOLS.md`).

## Tips & Tricks

- Book **net** with a tax key; never add VAT lines yourself.
- Amounts are DE format (`1.200,00`).
- Re-importing a bank CSV skips lines already known, so importing twice is safe.
- `buchcraft accounts add` adds your own account with a tax key (for example 7610 Fachliteratur).
- Hand the Steuerberater the Saldenliste and the journal export.

## Common Pitfalls & Safety

- **Nothing is ever edited.** A wrong entry stays and is reversed with a Storno.
- **Closed months stay closed**: no bookings or Storno dates in them afterwards.
- **U30 is a pre-fill**; you type it into FinanzOnline yourself. BuchCraft submits nothing.
- **Drafts are not bookings.** AfA and expenses from other apps wait until you approve them;
  agents never book directly from outside input. Over MCP, approving a draft is refused: a person
  does it in the window or with `buchcraft drafts approve`.
- **Chat with a cloud model** sends your question and tool results to that provider; a local
  model keeps them on the computer. Tool calls wait for Allow once.
- **The MCP server only reads CSV files** in folders allowed with `--allow-path`.
- This is a bookkeeping tool, not tax advice; it does not replace a Steuerberater.

## Planned Extensions

Not built yet, from `docs/PRD.md` (as of 2026-12-13):

- DATEV handoff (DATEV CSV, SKR03/04 export).
- An archive of e-invoices in their original format with hash verification.
- Verfahrensdokumentation generator and the Z1/Z2/Z3 audit bundle.
- CAMT.053 bank import.

From `docs/TIERED_PLAN.md`: the full eight-menu bar, the five-dialog Help suite, the fleet
navigation pattern, a glyph check, `--smoke` parity and a standalone NSIS installer.

## Other Crafts

- **AssetCraft** sends year-end AfA as drafts (`asset.depreciation_due`).
- **SMBCraft** embeds BuchCraft and writes expenses as drafts on the purchase-invoice book
  directly into BuchCraft's database.
- AfA arrives over the craft-biz bus; `buchcraft inbox-drain` fetches it. StockCraft also sends
  cost-of-goods and inventory events, which BuchCraft does not apply yet (as of 2026-12-13).

## Reference

The task guide that follows was the whole of this file before 2026-12-13 and is kept as it was.

# buchcraft help

Task-oriented guide. Every command also exists as an MCP tool ([docs/TOOLS.md](docs/TOOLS.md)); add `--json` for machine-readable output; `buchcraft <command> --help` lists all options. The desktop window (`buchcraft-app`, or `start.bat`) shows the same data in 8 views.

## First setup

```powershell
buchcraft accounts seed          # EKR chart with tax keys (or: buchcraft demo-seed to look around)
buchcraft accounts list
buchcraft accounts add 7610 "Fachliteratur" --kind expense --tax-key V10
```

## Booking

Book **net** lines with a tax key; buchcraft adds the VAT line itself. Amounts are DE format (`1.200,00`), never floats.

```powershell
# One-liner for the common case: gross amount, account gets net, VAT added, contra gets -gross
buchcraft gross --date 05.11.2026 --kreis ER --account 7600 --contra 2800 --gross "120,00" --tax-key V20 "Büromaterial"

# Any entry as JSON (file with @)
buchcraft book @entry.json
```

Belegkreise: AR (Ausgangsrechnungen), ER (Eingangsrechnungen), BK (Bank), KA (Kassa), SO (Sonstige). Belegnummern are assigned per year and Kreis (`ER-2026-0007`).

**Mistakes are never edited.** Reverse with a Storno entry; both point at each other:

```powershell
buchcraft reverse 17 --date 06.11.2026 --reason "falsches Konto"
```

## Bank statements

```powershell
buchcraft bank import D:\Bank\george-2026-11.csv   # Erste George CSV; re-import skips known lines
buchcraft bank unmatched
buchcraft bank book 42 --account 7380 --tax-key V20 --description "A1 Internet"
```

## Drafts from other apps

assetcraft sends depreciation (AfA) as drafts. Nothing is booked until you approve:

```powershell
buchcraft inbox-drain
buchcraft drafts list
buchcraft drafts approve 3       # or: drafts discard 3
```

## Month end

```powershell
buchcraft journal --from 01.11.2026 --to 30.11.2026
buchcraft balance --from 01.01.2026 --to 30.11.2026      # Saldenliste
buchcraft ledger 2800 --from 01.11.2026 --to 30.11.2026  # Kontoblatt
buchcraft u30 2026-11                                    # UVA pre-fill (KZ 000, 006, 011, 016, 017, 022, 029, 057, 060, 065, 066, 070, 072, 095)
buchcraft export --from 01.01.2026 --to 31.12.2026 D:\Temp\journal-2026.csv
buchcraft close-month 2026-11                            # no more bookings or Storno dates in November
```

The U30 output is a pre-fill to type into FinanzOnline yourself; buchcraft does not submit anything.

## Troubleshooting

- **"entry does not balance"**: the lines must sum to exactly 0,00 including the generated VAT line; book net amounts with a tax key, do not add VAT lines yourself.
- **"period is closed"**: book into the next open month or Storno there; closed months stay closed.
- **Bank import found 0 lines**: the CSV header is not one of the known George layouts yet; send a sample (header only) so the alias table can be extended.
- **MCP cannot read the CSV**: start the server with `--allow-path <folder>`.
