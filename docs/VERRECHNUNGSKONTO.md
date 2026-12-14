# Verrechnungskonto watch (planned)

**Status:** planned, not built (design 2026-12-14). Nothing in this file works yet.
**Full design:** `mcp-central-docs/projects/craft-fleet-expansion/specs/2026-12-14-gesellschafter-verrechnungskonto-design.md`

> Not tax advice. buchcraft will compute balances, exposure and deadlines and prepare a worksheet.
> Whether a loan is fremdueblich and what is filed is decided with the Steuerberater.

## The rule in short

From fiscal years ending in 2027, § 8 Abs. 2a KStG (Budgetbegleitgesetz 2027-2028) treats a GmbH's
open receivable against a shareholder who is a natural person (direct or indirect, plus nahestehende
Personen) as distributed, to the extent it exceeds **EUR 50,000 at the Bilanzstichtag**. 27.5 % KESt
follows, due within a week of the Zufluss (day after the resolution on the annual accounts, latest
five months after the Stichtag). The only ways out are settling the balance or converting it into a
fremdueblich loan **by the Stichtag**. Calendar-year companies first meet it on 31.12.2027; a fiscal
year ending 31.1. already on 31.1.2027.

## What buchcraft will do

| Piece | What |
|---|---|
| Shareholder accounts | Account attribute `party_ref` (person code from the SetupCraft dossier) and `party_kind` (receivable, liability, loan). One account per shareholder or related person. Additive schema migration. |
| `gvk status` / `buch_gvk_status` | Balance per person and per group (shareholder + related persons), accrued interest, exposure above the threshold, KESt, next Stichtag, days left |
| `gvk forecast` / `buch_gvk_forecast` | Projected balance at the next Stichtag and "settle X or convert Y by DATE" |
| `gvk worksheet` / `buch_gvk_worksheet` | Steuerberater worksheet (md + CSV) with criteria checklist, rule parameters, sources and the open questions with their chosen defaults |
| Loan register | `shareholder_loans` table filled from contractcraft's `loan.executed` event; schedule vs actual payments; `loan.payment_missed` after 14 days |
| `gvk interest` / `gvk reclass` | **Drafts** for accrued interest and for moving a converted amount from the Verrechnungskonto to the loan account |
| `gvk assess` / `buch_gvk_assess` | Freezes the assessment after the closing, computes Zufluss and KESt due date, emits `gvk.assessed`; proposes KESt drafts |
| Window | New view "Verrechnungskonten" with traffic light per group and drill-down to Kontoblatt, loan schedule and checklist |
| Bus out | `gvk.warning` (T-90, T-30, T-7), `gvk.assessed`, `loan.payment_missed` to smbcraft and taskcraft |

## What it will not do

- Book anything without approval: all GVK commands create drafts or reports.
- Judge "fremdueblich" or "nahestehend": checklist and evidence only; relations must be confirmed by a person.
- Net liabilities against the receivable, or treat per-person thresholds, unless the user or Steuerberater switches that default (both are open legal questions).
- File the KESt-Anmeldung with FinanzOnline.
- Apply to non-Austrian companies: the rule comes from the jurisdiction profile and is absent for DE and others.

## Gap today (2026-12-14)

The EKR seed chart (`craft_biz::ekr`) has no shareholder receivable or loan account. Users who need
it now can add one with `accounts add` (kind `asset`) and watch the Saldenliste manually.
