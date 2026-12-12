---
title: Tax rules and salary structures
summary: How payroll knows the law (rule packs), how a company picks the way tax is worked out (formula or the authority's table), and how to build a salary structure on them. With Gambia PAYE worked through.
pages: /hr/config/payroll/structures/new, /hr/config/payroll/structures/{id}, /hr/config/payroll/structures/compose, /hr/config/payroll/tax-slabs/{id}
order: 20
---
# Tax rules and salary structures

This manual explains where income tax and social security come from in payroll, how they are loaded, how a company
chooses the way they are worked out, and how they end up on a payslip. Gambia's PAYE is used as the example all the
way through.

## In one minute

- The law lives in **rule packs**: one per tax or contribution and per edition, such as `gm.paye.2025_r2` (Gambia
  PAYE, 2025 bands). A pack holds the rates, the formula, where the figures come from, and its own tests.
- Packs ship with payroll and are **loaded once for the whole organization**; every company sees the same packs.
- A pack may offer **choices** of how it is worked out. Gambia PAYE offers two: the **formula** (exact) and **GRA's
  printed monthly table** (what employers look up). The company picks one per salary structure.
- A **salary structure** puts the company's earnings and deductions together with a pack. Payslips are worked out from
  the structure, never from the pack directly.
- Pay is worked out by the Swift payroll engine with exact decimals. The same engine runs in the app (the plugin) and in
  the kernel, so both give the same numbers.

## Rule packs

A rule pack is two files kept in the **swift_statutory_rules** repository: a description (`.json`) and one formula
(`.sfl`, the Swift Formula Language). The description says:

| Part | Meaning |
|---|---|
| Id | Country, rule and edition: `gm.paye.2025_r2`. |
| Country, kind, currency | `gm`, income tax, GMD. |
| Valid from / to | The dates the law applies. |
| Source | The law or notice it follows, with saved copies of the documents it was checked against. |
| Verified | True only once someone has checked every figure against the source. |
| Inputs | What the formula reads, such as `taxable` and `periods_per_year`. |
| Figures (constants) | The bands, rates and other numbers. |
| Choices (options) | Ways it may be worked out, if it offers more than one. |
| Tests | Cases with the expected answer and where that answer comes from. |

### Where a test's answer comes from

Each test says its **origin**:

- **authority**: printed by the tax authority itself (a row of its table, a worked example). This is the strongest
  proof.
- **secondary**: a third party's example (a payroll vendor).
- **calculated**: worked out by hand from the source's rates. It shows the formula applies the figures correctly, not
  that the authority agrees.

A pack whose tests fail is never loaded.

### Editions never change

Once a pack id is published it is never changed. A correction is a new edition with a new id. Gambia's PAYE pack
`gm.paye.2025` was replaced by **`gm.paye.2025_r2`**: the same bands, plus the choice of formula or table. Structures
built on the old edition keep it; new structures should use `_r2`.

### Verified and unverified packs

A pack nobody has checked against the law is marked **not verified**. Payroll refuses to use one unless the setting
**Allow unverified rule packs (test only)** is on (HR Configuration → Payroll → Payroll settings), and a pay run that
uses one cannot be approved. Gambia SSHFC (`gm.sshfc_employee.2025`, 5% of basic) is **not verified**: its rate comes
from payroll guides, not from SSHFC or the Act.

## How packs get into the organization

1. **Shipped with payroll.** Every pack is built into the payroll app (`assets/rule_packs.zip`).
2. **Loaded on install and on every upgrade.** Payroll adds each pack the organization does not have yet. A pack that
   is already there is left alone (editions never change). A pack whose own tests fail is skipped and named in the
   result. Packs are loaded 15 at a time; the rest follow in a background job.
3. **One copy for the whole organization.** Everything else in payroll (structures, pay runs, payslips, tax slabs) is
   kept per company. Rule packs are not: they are the law, so every company reads the same packs.
4. **By hand.** On **HR Configuration → Payroll → Tax and contribution rules**:
   - **Reload** loads packs added by an upgrade.
   - **Import a rule pack** adds one you were given. It must pass its own tests.
   - **Retire** stops a pack from being used in new structures. Structures already using it keep working.

**Tax rules** (HR Configuration → Payroll → Tax rules) shows each pack read-only: its explanation and sources, its
bands, its choices and its tests.

## Choices: the formula or the authority's table

Some tax authorities publish both the rates and a printed table employers read the tax from. The two can differ by a
little, because the table goes in steps. A pack can offer both; the company decides.

A choice only swaps some of the pack's figures. Nothing in payroll knows any country: another country's pack can offer
its own choices (another table step, another table edition) without any change to the app.

### Gambia PAYE (`gm.paye.2025_r2`)

**The bands (per year, GMD):**

| Yearly income | Rate |
|---|---|
| 0 – 36,000 | 0% |
| 36,000 – 46,000 | 5% |
| 46,000 – 56,000 | 10% |
| 56,000 – 66,000 | 15% |
| 66,000 – 76,000 | 20% |
| above 76,000 | 25% |

Each rate applies only to the part of income inside its band. GRA allows **no deductions**: the tax is charged on all
employment income (gross pay).

**Choice 1, Formula (the default).** The month's pay is turned into a year (× 12), the bands are applied, and the
result is shared back over the months (÷ 12). One rounding, at the end.

**Choice 2, GRA's printed monthly table.** GRA's table (*Income Tax Table for Monthly & Half Monthly Paid Employees,
2025*) has a row for every D5 of monthly pay. Each row's tax is the bands' tax where the row starts, plus the rest of
the row at the rate in force there. In effect, pay is treated as the top of its D5 row.

### A worked example: D24,812.50 a month

**Formula:**

1. A year: 24,812.50 × 12 = **297,750**.
2. The bands: 0 + 500 + 1,000 + 1,500 + 2,000, then 25% of (297,750 − 76,000) = 55,437.50. Total **60,437.50**.
3. A month: 60,437.50 ÷ 12 = **D5,036.46**.

**GRA table:** 24,812.50 falls in the row **24,810.01 – 24,815.00**, whose tax is **D5,037.08**: the tax on 24,815.

The table gives **D0.62 more**: the tax on the D2.50 between the pay and the top of its row. Neither is wrong. The
difference is always between D0 and D1.25 a month, and the table is never lower than the formula.

### A shortcut for anyone above D76,000 a year

For pay above D6,333.33 a month:

> PAYE for the month = 25% of the month's gross − **1,166.67**

The 1,166.67 is what the lower bands save: if all of the first 76,000 were taxed at 25% it would cost 19,000; the bands
charge 5,000; the difference is 14,000 a year, or 1,166.67 a month. Example: D55,312.50 a month gives
13,828.13 − 1,166.67 = **D12,661.46**.

### How well the table choice matches GRA

The table choice was checked against **all 19,401 rows** of GRA's 2025 table (D0 to D100,000 a month). It matches every
row but one: the first taxed row, **D3,000.01 – 3,005.00**, where GRA prints 0.25 and payroll gives 0.00. GRA is not
consistent at band edges (in that row it uses the band above the edge, in the row from D5,500.01 the band below), so no
single rule can give both. The pack's tests record this.

The table is for **monthly** pay. It has not been checked for half-monthly pay.

### Which should a company pick?

- **Table** if payroll must agree to the butut with what staff, auditors or GRA read from the printed table.
- **Formula** for tax on the exact pay. Existing structures keep the formula, so nothing changes until a company
  chooses otherwise.

## Building a salary structure

Open **HR Configuration → Payroll → Salary structures → New**.

| Field | What to put |
|---|---|
| Code | Short and stable, such as `GM-STAFF`. A later change is a new version of the same code. |
| Version | Such as `2025-01`. |
| Name | What people see. |
| Currency | Such as `GMD`. The rule's currency must be the same. |
| Components | Earnings and deductions from the component library, in the order their formulas need: basic pay first, then what reads it. |
| Rule | The tax or contribution rule. The list shows the rules of the company's country (every rule while the company has no country set). Leave it empty for a structure of components only. |
| How it is worked out | The rule's choices. For Gambia PAYE: *Formula (default)* or *GRA's printed monthly tax table*. Empty takes the default. |
| Charged on | **Gross pay** (every earning), **Taxable earnings** (leaves out components marked not taxable) or **Custom formula**. For Gambia PAYE, pick Gross pay: GRA allows no deductions. |
| Custom formula | Only with Custom formula, such as `basic` or `total("earning") - sshfc`. |
| Payslip label | The line's name on the payslip. Default: *Income tax*. |

**Create** saves the structure and opens it. The structure records which rule, which edition and which choice it uses.

### Things to know

- **A structure is never changed.** A change is a **New version**. Payslips keep the version they were made with, so
  an old payslip can always be explained.
- **The rule is copied into the structure** when it is made: its figures with the chosen option applied. Retiring or
  replacing the pack later does not change the structure.
- **Net pay cannot be the base.** Net pay depends on the tax, so a tax on net pay would depend on itself.
- **A rule reading more than one amount** cannot be set up on this form; it says so and points to `compose_structure`
  (the API).
- The form adds **one** rule. For PAYE and SSHFC in the same structure, use `compose_structure` with two packs for now.

## From structure to payslip

1. Put people on a structure: **HR Configuration → Payroll → Assign structure to a department**, or one person at a
   time.
2. Run payroll as usual (see the *Pay runs* manual). Each person's payslip is worked out from their structure.
3. **My payslips → a payslip** shows how each line was worked out, including the tax.

### Gambia: a full monthly payslip

Basic 25,000, housing 5,000, transport 2,000; PAYE on gross pay (formula); SSHFC 5% of basic (not verified).

| Line | Kind | How | Amount (GMD) |
|---|---|---|---|
| Basic salary | earning | input | 25,000.00 |
| Housing allowance | earning | input | 5,000.00 |
| Transport allowance | earning | input | 2,000.00 |
| Gross pay | info | every earning | 32,000.00 |
| SSHFC employee | deduction | 5% of basic | 1,250.00 |
| PAYE | deduction | bands on 384,000 a year, ÷ 12 | 6,833.33 |
| **Net pay** | | | **23,916.67** |
| SSHFC employer | employer | 10% of basic | 2,500.00 |

PAYE: 384,000 a year → 5,000 + 25% × 308,000 = 82,000 → **6,833.33** a month. SSHFC is not taken off before tax.

## Tax slabs

**HR Configuration → Payroll → Tax slabs** keeps bands a company types in itself (rather than a shipped pack): yearly
bands, rates in percent, an optional standard deduction, and the dates they apply. A slab is used by structures built
with `compose_structure` (the API). Rule packs are the better choice where one exists: they carry their source and tests.

## What is not there yet

- **The "no deductions allowed" warning.** The form only says it in its help. A real warning needs packs to say so in
  their description.
- **More than one rule on the form** (PAYE and SSHFC together): use `compose_structure` for now.
- **Choosing an option when making a new version** of a structure: a new version keeps the rules and choices as they
  were, unless the definition is edited by hand.
- **Tax slabs:** a slab's page (open it from the list) shows its bands with the tax owed at the top of each, sets or
  clears the last day of the edition (so next year's slab can start) and retires it. There is no interactive preview:
  read the tax at the top of a band, or call `preview_tax_slab`.
- **Structure from a tax slab:** *HR Configuration → Payroll → Structure from a tax slab* (`/hr/config/payroll/structures/compose`)
  takes library components and one slab; a tax component reads it as `bracket(taxable * periods_per_year, <constant>)`.
  It does not take a rule pack: use *New salary structure* for that.
- **SSHFC employer share:** no pack; it has to be written into the structure.
- **Half-monthly pay** with the GRA table choice: not checked.

## For administrators and developers

| What | Where |
|---|---|
| Rule packs (source) | `borjestech/swift_statutory_rules`, GitHub `borjes-tech/swift_statutory_rules`. `countries/<cc>/<name>.sfl` and `.json`. |
| Pack format | `schemas/tax_rule.schema.json` in that repository, and the engine's `docs/data-format.md`. |
| Payroll engine | `oss_swift_softwares/swift_payroll_engine` (crate `swift_payroll_core`). Choices are `RulePack::choose`. |
| Payroll app | `plugins/borjestech/hrms/hr_payroll`. The packs it ships: `assets/rule_packs.zip`. |
| Kernel payroll | `enterprise/facets/payroll`. It must run the same engine revision as the app. |

**Checking every pack:** in the engine repository,
`cargo run -p swift_payroll_engine -- check-rules ../../borjestech/swift_statutory_rules/countries`. Each test runs with
the choice it names.

**Shipping a pack change:** in the rules repository,
`python3 scripts/pack_zip.py <path to hr_payroll>/assets/rule_packs.zip`, then `cargo test` and `make build` in
hr_payroll, and raise the app's version so the upgrade loads it. A changed pack needs a **new id**.

**Adding choices to a pack:** add `options` to its description. Each choice names the figures it replaces, and those
figures must already be in the pack. Give each choice its own tests (`"options": { "method": "table" }` on the test),
preferably with **authority** figures.

See also [Pay runs](README.md) and [My payslips](my_payslips.md).
