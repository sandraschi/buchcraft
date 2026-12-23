use super::*;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).unwrap()
}

fn eur(s: &str) -> Money {
    Money::parse_de(s).unwrap()
}

fn ledger() -> Ledger {
    let mut l = Ledger::open_in_memory().unwrap();
    assert!(l.seed_chart().unwrap() > 30);
    l
}

fn line(account: u32, amount: &str, key: Option<TaxKey>) -> LineInput {
    LineInput {
        account,
        amount: eur(amount),
        tax_key: key,
        memo: None,
    }
}

/// Sales invoice: 1.200,00 gross receivable, 1.000,00 net revenue at 20%.
fn sale(l: &mut Ledger, date: NaiveDate) -> Entry {
    l.book(&EntryInput {
        date,
        kreis: Kreis::AR,
        beleg_nr: None,
        description: "Rechnung Beratung".into(),
        lines: vec![
            line(2000, "1.200,00", None),
            line(4000, "-1.000,00", Some(TaxKey::U20)),
        ],
    })
    .unwrap()
}

#[test]
fn engine_generates_tax_line_and_balances() {
    let mut l = ledger();
    let e = sale(&mut l, d(2026, 10, 5));
    assert_eq!(e.beleg_nr, "AR-2026-0001");
    assert_eq!(e.lines.len(), 3);
    let tax: Vec<&Line> = e.lines.iter().filter(|x| x.is_tax).collect();
    assert_eq!(tax.len(), 1);
    assert_eq!(tax[0].account, 3500);
    assert_eq!(tax[0].amount, eur("-200,00"));
    let sum = Money::sum(e.lines.iter().map(|x| x.amount)).unwrap();
    assert!(sum.is_zero());
    assert_eq!(sale(&mut l, d(2026, 10, 6)).beleg_nr, "AR-2026-0002");
}

#[test]
fn caller_cannot_double_count_vat() {
    // The old Gemini bug: caller books the tax line with a key too. Here the
    // engine would add a second tax line, so the entry no longer balances.
    let mut l = ledger();
    let err = l
        .book(&EntryInput {
            date: d(2026, 10, 5),
            kreis: Kreis::AR,
            beleg_nr: None,
            description: "double tax".into(),
            lines: vec![
                line(2000, "1.200,00", None),
                line(4000, "-1.000,00", Some(TaxKey::U20)),
                line(3500, "-200,00", None),
            ],
        })
        .unwrap_err();
    assert!(matches!(err, BuchError::Unbalanced { .. }), "{err}");
}

#[test]
fn rejects_bad_entries() {
    let mut l = ledger();
    let base = EntryInput {
        date: d(2026, 10, 5),
        kreis: Kreis::SO,
        beleg_nr: None,
        description: "x".into(),
        lines: vec![line(7600, "10,00", None), line(2700, "-9,99", None)],
    };
    assert!(matches!(
        l.book(&base).unwrap_err(),
        BuchError::Unbalanced { .. }
    ));
    let mut one = base.clone();
    one.lines.truncate(1);
    assert!(l.book(&one).is_err());
    let mut unknown = base.clone();
    unknown.lines = vec![line(1234, "1,00", None), line(2700, "-1,00", None)];
    assert!(matches!(
        l.book(&unknown).unwrap_err(),
        BuchError::NotFound(_)
    ));
    let mut zero = base.clone();
    zero.lines = vec![line(7600, "0,00", None), line(2700, "0,00", None)];
    assert!(l.book(&zero).is_err());
    let mut empty_desc = base;
    empty_desc.description = "  ".into();
    empty_desc.lines = vec![line(7600, "1,00", None), line(2700, "-1,00", None)];
    assert!(l.book(&empty_desc).is_err());
}

#[test]
fn input_tax_and_reverse_charge() {
    let mut l = ledger();
    let e = l
        .book(&EntryInput {
            date: d(2026, 10, 7),
            kreis: Kreis::ER,
            beleg_nr: Some("RE-4711".into()),
            description: "Bueromaterial".into(),
            lines: vec![
                line(7600, "50,00", Some(TaxKey::V20)),
                line(3300, "-60,00", None),
            ],
        })
        .unwrap();
    assert!(e
        .lines
        .iter()
        .any(|x| x.is_tax && x.account == 2500 && x.amount == eur("10,00")));
    let rc = l
        .book(&EntryInput {
            date: d(2026, 10, 8),
            kreis: Kreis::ER,
            beleg_nr: None,
            description: "Ware aus DE".into(),
            lines: vec![
                line(5000, "1.000,00", Some(TaxKey::IGE20)),
                line(3300, "-1.000,00", None),
            ],
        })
        .unwrap();
    assert_eq!(rc.lines.iter().filter(|x| x.is_tax).count(), 2);
}

#[test]
fn booked_rows_are_immutable_at_the_sql_level() {
    let mut l = ledger();
    let e = sale(&mut l, d(2026, 10, 5));
    assert!(l
        .conn
        .execute(
            "UPDATE lines SET amount_cents = 1 WHERE entry_id = ?1",
            params![e.id]
        )
        .is_err());
    assert!(l
        .conn
        .execute("DELETE FROM lines WHERE entry_id = ?1", params![e.id])
        .is_err());
    assert!(l
        .conn
        .execute("DELETE FROM entries WHERE id = ?1", params![e.id])
        .is_err());
    assert!(l
        .conn
        .execute(
            "UPDATE entries SET description = 'x' WHERE id = ?1",
            params![e.id]
        )
        .is_err());
}

#[test]
fn storno_links_both_ways_and_only_once() {
    let mut l = ledger();
    let e = sale(&mut l, d(2026, 10, 5));
    let st = l.reverse(e.id, d(2026, 10, 9), "falscher Betrag").unwrap();
    assert_eq!(st.reverses_id, Some(e.id));
    assert_eq!(st.beleg_nr, "ST-AR-2026-0001");
    assert_eq!(l.entry(e.id).unwrap().reversed_by_id, Some(st.id));
    let all = Money::sum(e.lines.iter().chain(st.lines.iter()).map(|x| x.amount)).unwrap();
    assert!(all.is_zero());
    assert!(l.reverse(e.id, d(2026, 10, 9), "again").is_err());
    assert!(l
        .reverse(st.id, d(2026, 10, 9), "storno of storno")
        .is_err());
    let e2 = sale(&mut l, d(2026, 10, 10));
    assert!(l.reverse(e2.id, d(2026, 10, 1), "before original").is_err());
    // A reversed sale contributes nothing to U30.
    let u = l.u30("2026-10").unwrap();
    assert_eq!(u.kz.get("022").copied(), Some(eur("1.000,00")));
}

#[test]
fn closed_periods_reject_bookings() {
    let mut l = ledger();
    let e = sale(&mut l, d(2026, 9, 30));
    l.close_period("2026-09").unwrap();
    assert!(matches!(
        l.book(&EntryInput {
            date: d(2026, 9, 15),
            kreis: Kreis::SO,
            beleg_nr: None,
            description: "late".into(),
            lines: vec![line(7600, "1,00", None), line(2700, "-1,00", None)],
        })
        .unwrap_err(),
        BuchError::PeriodClosed(_)
    ));
    // Storno must be dated in an open month.
    assert!(l.reverse(e.id, d(2026, 9, 30), "x").is_err());
    assert!(l.reverse(e.id, d(2026, 10, 1), "x").is_ok());
    assert!(l.close_period("2026-09").is_err());
    assert!(l.close_period("2026-13").is_err());
    assert_eq!(l.closed_periods().unwrap(), vec!["2026-09".to_string()]);
}

#[test]
fn u30_prefill_numbers() {
    let mut l = ledger();
    sale(&mut l, d(2026, 10, 5)); // 1.000 @20% -> 200 output tax
    l.book(&EntryInput {
        date: d(2026, 10, 6),
        kreis: Kreis::AR,
        beleg_nr: None,
        description: "Buch".into(),
        lines: vec![
            line(2000, "110,00", None),
            line(4010, "-100,00", Some(TaxKey::U10)),
        ],
    })
    .unwrap();
    l.book(&EntryInput {
        date: d(2026, 10, 7),
        kreis: Kreis::ER,
        beleg_nr: None,
        description: "Software".into(),
        lines: vec![
            line(7650, "300,00", Some(TaxKey::V20)),
            line(3300, "-360,00", None),
        ],
    })
    .unwrap();
    l.book(&EntryInput {
        date: d(2026, 10, 8),
        kreis: Kreis::ER,
        beleg_nr: None,
        description: "ig Erwerb".into(),
        lines: vec![
            line(5000, "500,00", Some(TaxKey::IGE20)),
            line(3300, "-500,00", None),
        ],
    })
    .unwrap();
    // Out of month: ignored.
    sale(&mut l, d(2026, 11, 1));
    let u = l.u30("2026-10").unwrap();
    let kz = |k: &str| u.kz.get(k).copied().unwrap_or(Money::ZERO);
    assert_eq!(kz("000"), eur("1.100,00"));
    assert_eq!(kz("022"), eur("1.000,00"));
    assert_eq!(kz("029"), eur("100,00"));
    assert_eq!(kz("060"), eur("60,00"));
    assert_eq!(kz("072"), eur("500,00"));
    assert_eq!(kz("070"), eur("500,00"));
    assert_eq!(kz("065"), eur("100,00"));
    // Output 200 + 10 + 100 (ig) = 310; input 60 + 100 = 160; payable 150.
    assert_eq!(u.output_tax, eur("310,00"));
    assert_eq!(u.input_tax, eur("160,00"));
    assert_eq!(kz("095"), eur("150,00"));
    assert!(l.u30("2026-1").is_err());
}

/// A software firm: cloud bills from abroad, goods to Germany, an export,
/// consulting for a client in the EU.
#[test]
fn u30_foreign_bills_and_exempt_sales() {
    let mut l = ledger();
    let mut book = |kreis, lines: Vec<LineInput>| {
        l.book(&EntryInput {
            date: d(2026, 10, 9),
            kreis,
            beleg_nr: None,
            description: "x".into(),
            lines,
        })
        .unwrap()
    };
    // Cloud bill from abroad, 400 net: the supplier is paid 400, the tax
    // is owed and deducted in the same return.
    let e = book(
        Kreis::ER,
        vec![
            line(7655, "400,00", Some(TaxKey::RC20)),
            line(3300, "-400,00", None),
        ],
    );
    assert_eq!(e.lines.len(), 4);
    book(
        Kreis::AR,
        vec![
            line(2000, "2.000,00", None),
            line(4100, "-2.000,00", Some(TaxKey::IGL)),
        ],
    );
    book(
        Kreis::AR,
        vec![
            line(2000, "700,00", None),
            line(4110, "-700,00", Some(TaxKey::EXP)),
        ],
    );
    let e = book(
        Kreis::AR,
        vec![
            line(2000, "5.000,00", None),
            line(4120, "-5.000,00", Some(TaxKey::NSTB)),
        ],
    );
    assert_eq!(e.lines.len(), 2, "no tax line on a sale at 0 %");
    let u = l.u30("2026-10").unwrap();
    let kz = |k: &str| u.kz.get(k).copied().unwrap_or(Money::ZERO);
    // Exempt sales are in the total and in their own line; the service
    // taxed abroad is in neither.
    assert_eq!(kz("000"), eur("2.700,00"));
    assert_eq!(kz("017"), eur("2.000,00"));
    assert_eq!(kz("011"), eur("700,00"));
    assert_eq!(kz("057"), eur("80,00"));
    assert_eq!(kz("066"), eur("80,00"));
    // A received service is not an acquisition of goods.
    assert_eq!(kz("070"), Money::ZERO);
    assert_eq!(kz("072"), Money::ZERO);
    assert_eq!(kz("065"), Money::ZERO);
    assert_eq!(u.output_tax, eur("80,00"));
    assert_eq!(u.input_tax, eur("80,00"));
    assert_eq!(kz("095"), Money::ZERO);
}

#[test]
fn small_business_sales_are_exempt_and_reported() {
    let mut l = ledger();
    l.book(&EntryInput {
        date: d(2026, 10, 9),
        kreis: Kreis::AR,
        beleg_nr: None,
        description: "Honorar".into(),
        lines: vec![
            line(2000, "900,00", None),
            line(4000, "-900,00", Some(TaxKey::KU)),
        ],
    })
    .unwrap();
    let u = l.u30("2026-10").unwrap();
    let kz = |k: &str| u.kz.get(k).copied().unwrap_or(Money::ZERO);
    assert_eq!(kz("000"), eur("900,00"));
    assert_eq!(kz("016"), eur("900,00"));
    assert_eq!(kz("022"), Money::ZERO);
    assert_eq!(kz("095"), Money::ZERO);
}

#[test]
fn balances_and_account_ledger() {
    let mut l = ledger();
    sale(&mut l, d(2026, 10, 5));
    sale(&mut l, d(2026, 10, 6));
    let b = l.balances(d(2026, 1, 1), d(2026, 12, 31)).unwrap();
    assert_eq!(b.total_debit, b.total_credit);
    let rev = b.rows.iter().find(|r| r.account == 4000).unwrap();
    assert_eq!(rev.saldo, eur("-2.000,00"));
    let (opening, rows) = l
        .account_ledger(2000, d(2026, 10, 6), d(2026, 10, 31))
        .unwrap();
    assert_eq!(opening, eur("1.200,00"));
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].running, eur("2.400,00"));
    assert!(l
        .account_ledger(1234, d(2026, 1, 1), d(2026, 12, 31))
        .is_err());
}

#[test]
fn bank_import_dedupes_and_books() {
    let mut l = ledger();
    let tx = |amount: &str, r: &str| BankTxInput {
        booking_date: d(2026, 10, 12),
        value_date: None,
        partner: Some("A1 Telekom".into()),
        iban: Some("AT611904300234573201".into()),
        reference: r.into(),
        amount: eur(amount),
        currency: "EUR".into(),
    };
    // Two identical coffee-style lines on the same day are both real.
    let batch = vec![
        tx("-60,00", "Rechnung 10/2026"),
        tx("-3,50", "Kaffee"),
        tx("-3,50", "Kaffee"),
    ];
    let s = l.import_bank(&batch).unwrap();
    assert_eq!((s.imported, s.duplicates), (3, 0));
    let again = l.import_bank(&batch).unwrap();
    assert_eq!((again.imported, again.duplicates), (0, 3));
    let open = l.bank_unmatched(100).unwrap();
    assert_eq!(open.len(), 3);
    let tel = open.iter().find(|t| t.amount == eur("-60,00")).unwrap();
    let e = l.bank_book(tel.id, 7380, Some(TaxKey::V20), None).unwrap();
    assert_eq!(e.kreis, Kreis::BK);
    assert!(e
        .lines
        .iter()
        .any(|x| x.account == 7380 && x.amount == eur("50,00")));
    assert!(e
        .lines
        .iter()
        .any(|x| x.account == 2500 && x.amount == eur("10,00")));
    assert!(e
        .lines
        .iter()
        .any(|x| x.account == 2800 && x.amount == eur("-60,00")));
    assert!(l.bank_book(tel.id, 7380, None, None).is_err());
    assert_eq!(l.bank_unmatched(100).unwrap().len(), 2);
}

#[test]
fn drafts_from_bus_are_booked_only_on_approval() {
    let mut l = ledger();
    let input = EntryInput {
        date: d(2026, 12, 31),
        kreis: Kreis::SO,
        beleg_nr: None,
        description: "AfA 2026 GOL-001".into(),
        lines: vec![line(7000, "1.333,33", None), line(620, "-1.333,33", None)],
    };
    let id = l
        .add_draft("assetcraft", "asset.depreciation_due", Some("ev-1"), &input)
        .unwrap()
        .unwrap();
    assert!(l
        .add_draft("assetcraft", "asset.depreciation_due", Some("ev-1"), &input)
        .unwrap()
        .is_none());
    assert_eq!(l.stats().unwrap()["entries"], 0);
    let e = l.approve_draft(id).unwrap();
    assert_eq!(e.lines.len(), 2);
    assert!(l.approve_draft(id).is_err());
    assert!(l.discard_draft(id).is_err());
    assert_eq!(l.drafts(true).unwrap().len(), 0);
}

#[test]
fn gross_input_splits_correctly() {
    let i = Ledger::gross_input(
        d(2026, 10, 1),
        Kreis::KA,
        "Taxi",
        7600,
        2700,
        eur("11,00"),
        Some(TaxKey::V10),
        None,
    )
    .unwrap();
    assert_eq!(i.lines[0].amount, eur("10,00"));
    assert_eq!(i.lines[1].amount, eur("-11,00"));
    assert!(Ledger::gross_input(
        d(2026, 10, 1),
        Kreis::KA,
        "x",
        7600,
        2700,
        Money::ZERO,
        None,
        None
    )
    .is_err());
}

#[test]
fn migrates_v1_database_to_v2() {
    let path = std::env::temp_dir().join(format!("buchcraft-mig-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(
            "CREATE TABLE meta (key TEXT PRIMARY KEY, value TEXT NOT NULL);
             INSERT INTO meta (key, value) VALUES ('schema_version', '1'), ('company_country', 'DE');
             CREATE TABLE accounts (number INTEGER PRIMARY KEY, name TEXT NOT NULL, kind TEXT NOT NULL, default_tax_key TEXT, active INTEGER NOT NULL DEFAULT 1);
             INSERT INTO accounts (number, name, kind) VALUES (2000, 'Forderungen', 'asset'), (4000, 'Erloese', 'revenue');
             CREATE TABLE entries (id INTEGER PRIMARY KEY, entry_date TEXT NOT NULL, kreis TEXT NOT NULL, beleg_nr TEXT NOT NULL, description TEXT NOT NULL, created_at TEXT NOT NULL, reverses_id INTEGER, reversed_by_id INTEGER, UNIQUE (kreis, beleg_nr));
             INSERT INTO entries (entry_date, kreis, beleg_nr, description, created_at) VALUES ('2026-10-05', 'AR', 'AR-2026-0001', 'alt', '2026-10-05T00:00:00Z');
             CREATE TABLE lines (id INTEGER PRIMARY KEY, entry_id INTEGER NOT NULL REFERENCES entries(id), account INTEGER NOT NULL REFERENCES accounts(number), amount_cents INTEGER NOT NULL, tax_key TEXT, is_tax INTEGER NOT NULL DEFAULT 0, memo TEXT);
             INSERT INTO lines (entry_id, account, amount_cents) VALUES (1, 2000, 120000), (1, 4000, -120000);",
        )
        .unwrap();
    }
    let l = Ledger::open(&path).unwrap();
    assert_eq!(l.meta("schema_version").unwrap().as_deref(), Some("2"));
    let e = l.entry(1).unwrap();
    // Backfilled under the stored DE profile: 8y to end of 2034.
    assert_eq!(e.retention_until, d(2034, 12, 31));
    assert!(!e.legal_hold);
    drop(l);
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

#[test]
fn reopens_file_database() {
    let path = std::env::temp_dir().join(format!("buchcraft-test-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    {
        let mut l = Ledger::open(&path).unwrap();
        l.seed_chart().unwrap();
        sale(&mut l, d(2026, 10, 5));
    }
    let l = Ledger::open(&path).unwrap();
    assert_eq!(l.stats().unwrap()["entries"], 1);
    drop(l);
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

/// A ledger seeded before the reverse-charge key existed gets its two tax
/// accounts on the next open; an unseeded ledger stays empty.
#[test]
fn older_chart_gets_new_tax_accounts_on_open() {
    let path = std::env::temp_dir().join(format!("buchcraft-test-rc-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    {
        let l = Ledger::open(&path).unwrap();
        assert_eq!(l.stats().unwrap()["accounts"], 0);
    }
    {
        let mut l = Ledger::open(&path).unwrap();
        assert_eq!(l.stats().unwrap()["accounts"], 0, "empty chart stays empty");
        l.seed_chart().unwrap();
        let gone = l
            .conn
            .execute("DELETE FROM accounts WHERE number IN (2515, 3515)", [])
            .unwrap();
        assert_eq!(gone, 2);
    }
    let mut l = Ledger::open(&path).unwrap();
    let e = l
        .book(&EntryInput {
            date: d(2026, 10, 9),
            kreis: Kreis::ER,
            beleg_nr: None,
            description: "Cloud".into(),
            lines: vec![
                line(7650, "400,00", Some(TaxKey::RC20)),
                line(3300, "-400,00", None),
            ],
        })
        .unwrap();
    assert_eq!(e.lines.len(), 4);
    drop(l);
    for ext in ["", "-wal", "-shm"] {
        let _ = std::fs::remove_file(format!("{}{ext}", path.display()));
    }
}

#[test]
fn retention_expiry_de_8y_and_so_10y() {
    let mut l = ledger();
    l.set_company_country("DE").unwrap();
    let ar = sale(&mut l, d(2026, 10, 5));
    assert_eq!(ar.retention_until, d(2034, 12, 31));
    assert!(!ar.legal_hold);
    // SO rows are book-like: 10y in DE.
    let so = l
        .book(&EntryInput {
            date: d(2026, 3, 2),
            kreis: Kreis::SO,
            beleg_nr: None,
            description: "Abschreibung".into(),
            lines: vec![line(7000, "100,00", None), line(620, "-100,00", None)],
        })
        .unwrap();
    assert_eq!(so.retention_until, d(2036, 12, 31));
    // Storno gets its own retention date from the Storno date.
    let st = l.reverse(ar.id, d(2026, 10, 9), "fix").unwrap();
    assert_eq!(st.retention_until, d(2034, 12, 31));
}

#[test]
fn retention_block_delete_before_expiry() {
    let mut l = ledger();
    l.set_company_country("DE").unwrap();
    let e = sale(&mut l, d(2026, 10, 5));
    let err = l.try_purge_entry(e.id).unwrap_err();
    assert!(
        matches!(&err, BuchError::RetentionLocked { until, .. } if until == "2034-12-31"),
        "{err}"
    );
    // Direct retention date tampering is blocked by the trigger.
    assert!(l
        .conn
        .execute(
            "UPDATE entries SET retention_until = '2027-01-01' WHERE id = ?1",
            params![e.id]
        )
        .is_err());
}

#[test]
fn retention_hold_overrides_expiry() {
    let mut l = ledger();
    l.set_company_country("US").unwrap();
    // 2010 booking under US 3y: expired since 2013-12-31.
    let old = l
        .book(&EntryInput {
            date: d(2010, 1, 15),
            kreis: Kreis::AR,
            beleg_nr: None,
            description: "old".into(),
            lines: vec![
                line(2000, "120,00", None),
                line(4000, "-100,00", Some(TaxKey::U20)),
            ],
        })
        .unwrap();
    assert_eq!(old.retention_until, d(2013, 12, 31));
    // Past retention: still never deleted, but NOT retention-locked.
    assert!(matches!(
        l.try_purge_entry(old.id).unwrap_err(),
        BuchError::Invalid(_)
    ));
    // A hold re-locks even an expired entry.
    l.set_legal_hold(old.id, "auditor", "Betriebspruefung 2012-2014")
        .unwrap();
    let held = l.retention_status(old.id).unwrap();
    assert!(held.locked);
    assert!(held.legal_hold);
    let hold_err = l.try_purge_entry(old.id).unwrap_err();
    assert!(
        matches!(hold_err, BuchError::RetentionLocked { .. }),
        "{hold_err}"
    );
    l.release_legal_hold(old.id, "auditor", "pruefung done")
        .unwrap();
    assert!(!l.retention_status(old.id).unwrap().legal_hold);
}

#[test]
fn retention_profile_at_uk_us_and_real_estate() {
    let mut l = ledger();
    l.set_company_country("AT").unwrap();
    assert_eq!(
        l.retention_until_for(d(2026, 5, 1), Kreis::AR, false)
            .unwrap(),
        d(2033, 12, 31)
    );
    assert_eq!(
        l.retention_until_for(d(2026, 5, 1), Kreis::AR, true)
            .unwrap(),
        d(2048, 12, 31)
    );
    l.set_company_country("UK").unwrap();
    assert_eq!(
        l.retention_until_for(d(2026, 5, 1), Kreis::ER, false)
            .unwrap(),
        d(2032, 12, 31)
    );
    l.set_company_country("US").unwrap();
    assert_eq!(
        l.retention_until_for(d(2026, 5, 1), Kreis::BK, false)
            .unwrap(),
        d(2029, 12, 31)
    );
    assert!(l.set_company_country("XX").is_err());
    // Stats carry the profile and the lock counts.
    let s = l.stats().unwrap();
    assert_eq!(s["company_country"], "US");
    assert_eq!(s["retention"]["locked"], 0);
}
