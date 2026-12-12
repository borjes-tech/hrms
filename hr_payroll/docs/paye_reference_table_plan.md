# PAYE against an authority's printed table: plan

Status: **steps 1-3 built, step 4 and the decisions below still open** (written 2026-12-09, built 2026-12-11).

Built: the CSV (`countries/gm/gra_income_tax_table_2025.csv`) and `scripts/check_gra_table.py`; engine `lookup()`, `fail()`, `reference_tables`,
table SHA-256, row-by-row check in `check-rules` (engine 7c8f44b); pack `gm.paye.2025_r3` with the `lookup` choice (monthly only,
refused above D100,000, default still *formula*); hr_payroll stores a pack's tables, records their hashes on each structure
(`packs[].tables`) and has the approval gate, switched by the pack's `check.enforce` (off in r3 until the accountant answers).
Not built: step 4 (needs the accountant) and the half-monthly check. Context: payroll for a company of about 300 employees in
Gambia, so a silent error repeats every month for everyone.

## What exists today

- `gm.paye.2025_r2` (in `swift_statutory_rules`, `countries/gm/paye_2025_r2.{json,sfl}`) offers two methods:
  - **formula** (default): `bracket(pay * 12, brackets) / 12`.
  - **table**: the same formula with `table_step = 5`. It *emulates* GRA's printed monthly table (rows D5 wide). It is
    not a lookup.
- The emulation matched all 19,401 rows of GRA's 2025 table except D3,000.01-3,005.00 (GRA prints 0.25, the pack gives
  0.00). That check was done once; the script is not in the repository.
- The table exists only as `sources/gm/gra_income_tax_table_2025.pdf`. There is no CSV. The pack keeps 13 tests.
- Nothing in `hr_payroll` reads or compares the table. The plugin only passes the chosen option to the engine.
- The formula is never above GRA's table (gap D0 to D1.25 per person per month), so the formula always errs on the
  side of under-remitting against the printed table.

## Principle

hr_payroll knows only "a rule pack gives me a number". Country data lives in the pack and is read by the engine. A new
country ships its own data and needs no change to hr_payroll.

## Contract

1. **Data.** A CSV beside the pack, e.g. `countries/gm/gra_income_tax_table_2025.csv` (`from,to,tax`).
2. **Declaration.** A new optional pack block:
   ```json
   "reference_tables": {
     "gra_monthly": { "file": "gra_income_tax_table_2025.csv", "columns": ["from", "to", "tax"],
                      "source_ref": "gm/gra_income_tax_table_2025.pdf" }
   }
   ```
   The schema (`schemas/tax_rule.schema.json`) has `additionalProperties: false`, so the schema and the engine change
   first.
3. **Lookup.** The engine exposes `lookup(pay, table)` to the formula. The `method` option selects it: *table* becomes
   a real lookup, so GRA's figure comes out exactly, edge row included.
4. **Check.** The engine's `check-rules` runs the formula against every table row and reports the differences. The pack
   states its own `tolerance`.
5. **Gate.** At run time a pack with a table and a tolerance flags a payslip whose PAYE differs by more than the
   tolerance, and the pay run cannot be approved (same pattern as unverified packs).

## Decisions

| Question | Decision |
|---|---|
| Lookup, check or both | Both, with the check as an approval gate (the company is large enough that errors repeat). |
| Tolerance | Stated by the pack, never by the app. Gambia: 0 on the lookup; D0.01 on the offline check (rounding only). |
| Edge row D3,000.01-3,005.00 | Lookup returns GRA's printed 0.25. Recorded in the pack as an `authority` test with a note. Confirm with GRA or the accountant. |
| Default method | `_r2` keeps *formula* (a silent default change would change pay). A new edition **`_r3`** may default to *table*, once the accountant confirms which one an employer must use. Old structures keep `_r2`. |

## Guards the lookup needs

- **Above the table.** The table ends at D100,000 a month. Above it the pack must define the behaviour (fall back to
  the bands, or refuse). Never return the last row.
- **Non-monthly pay.** The table is monthly only. The pack must refuse the table option for other frequencies.
- **Extraction accuracy.** The PDF-to-CSV conversion is checked three ways: the formula must match every row (a wrong
  digit shows as a mismatch), no gaps or overlaps between rows, the row count, then a spot check against the PDF.
- **Reproducibility.** A structure records the pack id, edition and a hash of the table it used, so any old payslip
  can be re-derived. Do not copy 19,401 rows into every structure version. (Not checked: how structures store a pack
  today, so this may be larger than it sounds.)

## Order of work

1. Extract the CSV; add the offline check and the cross-check (`swift_statutory_rules`, engine `check-rules`).
2. `lookup` function and schema change, with the out-of-range and non-monthly rules (engine, schema).
3. Approval gate and table hash on structures (engine, `hr_payroll`, and the facet `enterprise/facets/payroll`; all on
   the same engine revision).
4. Publish `gm.paye.2025_r3` after the accountant answers. Run one real month with both methods side by side, compare per
   employee, and have the accountant sign off before switching.

## Blocker outside PAYE

`gm.sshfc_employee.2025` (5% of basic) is **not verified**: the rate comes from payroll guides, not from SSHFC or the
Act. The employer 10% has no pack. Payroll refuses to approve a run that uses an unverified pack, which is correct.
Verify the rates before go-live; the "allow unverified packs" setting is for testing only.

## Open

- Which method the law requires of an employer (formula or printed table): ask the accountant or GRA.
- Whether the run-time gate or only the offline check ships first.
- Half-monthly pay with the table: unchecked.
