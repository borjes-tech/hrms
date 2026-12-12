# Tax setup: what exists and what is missing

> **Update 2026-12-11.** Built since: the tax slab page (`/hr/config/payroll/tax-slabs/{id}`: bands, end date, retire) and the
> *Structure from a tax slab* screen (`/hr/config/payroll/structures/compose`). Still missing: the slab preview as a page, a screen
> for a new structure *version* (still raw JSON), the "no deductions allowed" warning, and a screen mixing a pack with a slab.
>
> **Update 2026-12-08.** Done since this was written: rule pack options (formula or the authority's table) in the
> engine and the packs; a **New salary structure** page (`/hr/config/payroll/structures/new`) with the rule, its
> choice and the base (gross by default); `compose_structure` takes rule packs; packs are kept once for the whole
> organization; the Rule picker follows the company's country. The reader's guide is the manual
> `manuals/tax_rules.md` (in the app: *Tax rules and salary structures*). Still open: listed there under
> "What is not there yet".

Checked 2026-12-08 against `hr_payroll` and `hr_config` (the screens live in `hr_config`, under HR Configuration → Payroll).

## Two ways to describe income tax

| | Rule pack (`pay_rule_pack`) | Tax slab (`pay_tax_slab`) |
|---|---|---|
| What it is | A country rule shipped in `assets/rule_packs.zip` (or imported): a formula, its bands, its legal source and its own tests. Example: `gm.paye.2025`. | Yearly bands plus an optional standard deduction, typed in by the company, dated with `valid_from` / `valid_to`. |
| Used by | `create_structure` with `packs[]` | `compose_structure` with `slabs[]` (the bands become a `bracket()` constant) |
| Odoo equivalent | Salary rule + rule parameter shipped by a localisation module | Rule parameter values (the tax table) |

## Screens that exist (`hr_config/pages`)

| Screen | Route | Does |
|---|---|---|
| Tax and contribution rules | `/hr/config/payroll/rule-packs` | List packs, reload the shipped ones, retire one |
| Import a rule pack | `/hr/config/payroll/rule-packs/new` | Import a pack |
| Tax rules | `/hr/config/payroll/tax-rules` | Read-only list of packs |
| Tax rule | `/hr/config/payroll/tax-rules/{id}` | One pack: description, sources, **bands**, **tests** |
| Tax slabs | `/hr/config/payroll/tax-slabs` | List slabs |
| New tax slab | `/hr/config/payroll/tax-slabs/new` | Create a slab (rates in percent) |
| Salary components | `/hr/config/payroll/components` (+ new, edit) | The `pay_component` library, including `is_taxable` |
| Payroll settings | `/hr/config/payroll/settings` | `allow_unverified_rules`, periods, etc. |
| Structures | `/hr/payroll/...` (`hr_payroll/pages/structure*.xml`) | List, view (pack list is read-only), retire, new version as raw JSON |

## Missing

### Choosing what PAYE is charged on
- A pack's inputs (for PAYE: `taxable`) are mapped to a formula per structure in `PackUse.arguments` (`src/setup.rs:33`). Gross, taxable earnings, basic or any other formula all work, **but only through the API**: no screen lets you pick it.
- There is no default. If you leave the mapping out, `as_component` refuses the structure; nothing falls back to gross.
- `create_structure_version` copies the old pack list as it was (`src/setup.rs:427`). The only way to change the base is to edit the formula inside the definition JSON by hand.
- Nothing warns when the base goes against the country's rule. GRA (Gambia) taxes total employment income with no deductions, yet a structure can still set `taxable` to `basic`.
- Net pay depends on PAYE, so it cannot be the base. The engine should refuse that as a circular reference (not tested).

### Building a structure
- No screen for `create_structure` with packs (choose a pack, its component id/label/kind, and its argument formulas).
- No screen for `compose_structure` (components from the library plus a tax slab).
- A new version can only be made by editing the definition as raw JSON.

### Tax slabs
- No detail or edit page: once created, you can't see a slab's bands from the UI (the list doesn't show them).
- `retire_tax_slab` and `preview_tax_slab` exist as handlers, but no page calls them.
- No way to end an edition (`valid_to`) so a new one can start: `create_tax_slab` refuses overlapping editions, and the UI can't set `valid_to` afterwards.

### Rule packs
- A pack's constants (bands, rates) can't be changed. To change them you import a new pack, which is by design: payslips record each pack's hash.
- Some packs carry rates only partly: `gm.sshfc_employee.2025` has the employee 5% only and is `verified: false`; the employer 10% has no pack and has to be written into the structure by hand.

## Suggested order
1. A "PAYE base" choice on a structure-from-packs screen: gross (default) / taxable earnings / basic / custom formula, with a warning when the country pack says no deductions are allowed.
2. A tax slab detail page: bands, retire, preview, end date.
3. A `compose_structure` screen.
