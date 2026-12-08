---
title: Setting up payroll
summary: From an empty company to an approved payslip. Settings, periods, components, salary structures, putting people on them, what a payslip reads and how it is worked out, and a full Gambia example.
pages: /hr/payroll, /hr/payroll/new, /hr/payroll/{id}, /hr/config/payroll/structures, /hr/config/payroll/structures/new, /hr/config/payroll/structures/{id}
order: 1
---
# Setting up payroll

This manual takes a company from nothing to its first approved payslip, and explains how each part works on the way.
For the tax side in depth (rule packs, the formula or the authority's table) see
[Tax rules and salary structures](tax_rules.md). For running payroll every month see [Pay runs](README.md).

## The parts and how they fit

```
Employee (HR)          wage, currency, hire and leaving dates
      │
Assignment             which salary structure the person is on, from when
      │
Salary structure       the list of components, in order, and one tax rule
      │   └── components   (earnings, deductions, employer costs, working figures)
      │   └── rule pack    (income tax, social security: the law)
      │
Pay run                a period: everyone on a structure, worked out together
      │
Payslip                one person's lines for the period
```

- **Where things live.** Setup (settings, periods, banks, components, structures, tax rules) is in the **HR
  Configuration** app, under *Payroll*. Running payroll is in the **Payroll** app. The wage is set on the employee in
  the **HR** app.
- **Who may do it.** Payroll administrator: settings, components, structures, assignments. Payroll clerk: runs and
  their inputs. Payroll approver: approves runs made by someone else. Payroll finance: marks runs paid.
- **Per company.** Settings, structures, runs and payslips are kept per company: switch company to set up another.
  Tax rules are shared by every company.

## The order to set up

1. Payroll settings
2. Payroll periods (optional)
3. Banks (for the bank file)
4. The employees' wages (HR)
5. Salary components
6. A salary structure
7. Put people on it
8. A first pay run

## 1. Payroll settings

**HR Configuration → Payroll → Payroll settings**

| Setting | What it does |
|---|---|
| Pay periods per year | 12 for monthly pay (the default), 24 for half-monthly, 26 for fortnightly, 52 for weekly. Tax rules use it to turn a period's pay into a year. |
| Runs must fall in an open payroll period | When on, a pay run can only be made for dates inside an open period (step 2). |
| Pay suspended employees | When off (the default), a suspended employee is left out of runs. |
| Use declared exemptions until proof is verified | When on, an employee's tax exemption counts as soon as it is declared; when off, only once its proof is verified. |
| Allow unverified rule packs (test only) | Lets structures use tax rules nobody has checked against the law. Never on for real pay: a run using one cannot be approved. |
| Tell employees when a payslip is ready | Emails people when their payslip can be read. |
| Paying account | Company name, IBAN and BIC written into the bank file. |

## 2. Payroll periods (optional)

**HR Configuration → Payroll → Payroll periods → New**: a name, from and to dates, and optionally a company (empty
applies to every company). Periods of the same company cannot overlap. A period is **open** or **closed**; with the
setting *Runs must fall in an open payroll period* on, closing a period stops new runs in it. A closed period is
reopened before its dates are changed.

## 3. Banks

**HR Configuration → Payroll → Banks** and **Bank branches**: the banks your people are paid into, with their SWIFT
code. The employee's account is on the employee in HR.

## 4. The employees' wages

The wage comes from the employee's **employment terms** in the **HR** app (the *Wage*, with its currency, and the
hire date). A position can give the wage too (*Wage comes from*). Payroll reads, for the run's period:

- the **wage**, as the input `base_salary`;
- the **currency**, which must be the salary structure's currency, or the person gets an error;
- the **hire and leaving dates**, to count the days worked.

Someone who has left (resigned, terminated, retired) but has no leaving date gets an error rather than a full month's
pay. Someone not employed at all in the period is skipped.

## 5. Salary components

**HR Configuration → Payroll → Salary components → New**

A component is one line of a payslip. It is kept in a library and reused by structures.

| Field | Meaning |
|---|---|
| Label | What the payslip shows. Its **code** is made from it: *Basic salary* → `basic_salary`. Formulas use the code. |
| Kind | **earning** (added to pay), **deduction** (taken from pay), **employer** (paid by the company on top: not in net pay), **info** (a working figure shown on the payslip, never added: gross, taxable pay). |
| Amount from | **formula**, **input** (a value given per person, such as `base_salary`) or **amount** (the same fixed amount for everyone). |
| Formula / Input name / Fixed amount | The one that goes with *Amount from*. |
| Only when | A condition: the line is zero unless it is true, such as `overtime_hours > 0`. |
| Taxable earning | On by default. An earning that is taxable is tagged `taxable`, so `total("taxable")` adds it. Turn off for an allowance the law exempts. |
| Pro-rata by days worked | Scales the amount by days worked over days in the period, for someone who joined or left mid-period. |
| Statistical only | The line is shown but never added (it becomes info). |

**Editing a component** changes only structures built afterwards: a structure keeps the text it was built with. The
code and the kind never change.

### Writing formulas

Formulas use exact decimals (never rounding errors). A formula reads other components by their **code**, inputs by
name, and totals by tag.

| Write | Means |
|---|---|
| `basic` | The amount of the component `basic`. |
| `base_salary`, `days_worked`, `period_days`, `periods_per_year` | Inputs the run gives (see *What a payslip reads*). |
| `pct(basic, 20)` | 20% of `basic`. |
| `total("earning")` | Every earning: gross pay. Also `"deduction"`, `"employer"`, `"info"`. |
| `total("taxable")` | Every taxable earning. |
| `min(a, b)`, `max(a, b)`, `abs(x)` | Smallest, largest, without sign. |
| `round(x, 2)`, `floor(x)`, `ceil(x)` | Rounding (`round` is half away from zero). |
| `clamp(x, low, high)` | `x` held between two limits, such as a contribution capped at a ceiling. |
| `prorate(amount, part, whole)` | `amount × part / whole`, such as `prorate(base_salary, days_worked, period_days)`. |
| `bracket(x, table)` | Tax by bands on `x`. |
| `a > b ? x : y` | If, then, else. Also `>=`, `<`, `<=`, `==`, `!=`, `&&`, `\|\|`. |

Codes are lower case: write `basic`, never `Basic`.

## 6. A salary structure

**HR Configuration → Payroll → Salary structures → New**

| Field | What to put |
|---|---|
| Code, version, name | Such as `GM-STAFF`, `2025-01`, *Staff, Gambia*. |
| Currency | The currency people on it are paid in. |
| Components | From the library, **in the order their formulas need**: `basic` before `housing` if housing is a share of basic. |
| Rule | The income tax (or a contribution) for the company's country, such as `gm.paye.2025_r2`. |
| How it is worked out | The rule's choices, such as the formula or the authority's printed table. |
| Charged on | Gross pay, taxable earnings, or your own formula. |
| Payslip label | Default *Income tax*. |

The rule comes **after** the components, so it can read their totals. The structure page shows what it declares,
whom it is on, and which rules it uses.

**A structure is never changed.** **New version** on a structure's page makes the next version from an edited copy of
its definition (JSON); the old version stays, so payslips made with it can still be explained. **Retire** stops a
structure from being assigned; people already on it keep it.

The form adds one rule. A structure with two (income tax and a social security pack), slabs typed in by the company,
or a rule reading more than one amount, is built with the API `compose_structure`.

## 7. Put people on it

**HR Configuration → Payroll → Assign structure to a department**: everyone in a department (up to 100 at a time),
from a date, optionally to a date. People already on another structure for those dates are reported, not changed.

A person can be on one structure at a time. The assignment can also carry **values for that person** (an allowance
only they get, a fixed housing amount), which the structure reads as inputs.

## 8. What a payslip reads

When a run is calculated, each person's structure gets these values, each only if the structure asks for it:

| Input | Comes from |
|---|---|
| `base_salary` | The wage in their employment terms. |
| `period_days` | Days in the run's period. |
| `days_worked` | Days of the period they were employed (hire and leaving dates). |
| `periods_per_year` | Payroll settings. |
| `unpaid_leave_days` | Unpaid leave taken in the period (Leave). |
| `overtime_hours` | Overtime in the period (Attendance), as hours: 90 minutes is 1.50. |
| `loan_deduction` | Staff loan repayments due (Loans). |
| `exemptions_annual` | Their tax exemptions for the year (declared, or verified only: see settings). |
| `other_income_annual` | Other income they declared for the year. |
| `adj_<code>` | Compensation adjustments of that code for the period (awards, bonuses, deductions), such as `adj_bonus`. |
| Any other name | From the person's assignment, then from inputs set on the run (the run's value wins). |

An input the structure asks for that has no value is zero.

## How a payslip is worked out

1. **Each component, in dependency order.** A formula is worked out once the components it reads are. A component
   whose *Only when* is false is zero.
2. **Rounding.** Every line is rounded to two decimals, half up, unless the structure says otherwise. A tax rule
   rounds once, at the end of its own formula.
3. **Totals.** Gross is every earning; deductions every deduction; **net = gross − deductions**. Employer lines are
   the company's cost on top, not in net pay. Info lines are shown, never added.
4. **When deductions are more than gross.** By default that person's payslip fails with the reason, so nobody is paid
   a negative amount unseen. A structure can instead hold net at zero (deductions are taken in order until pay runs out;
   what could not be taken is shown as a shortfall) or allow negative net pay (recovering an overpayment).
5. **Every line is explained.** On the payslip, *how it was worked out* shows each line's formula and the values it read.

The same calculation runs in the Payroll app and, for large runs, in the kernel on every core: both use the same
payroll engine, so they give the same numbers.

## A full example: a company in Gambia

**Goal:** monthly pay for staff in GMD with Gambia PAYE (GRA's table) and SSHFC.

**1. Settings.** Pay periods per year: 12. Leave *Allow unverified rule packs* off: this example writes SSHFC as
components, and the PAYE rule is verified.

**2. The employee.** In HR, Awa Jallow, hired 2024-03-01, wage **25,000 GMD** a month.

**3. Components** (HR Configuration → Payroll → Salary components → New):

| Label → code | Kind | Amount from | Value | Taxable | Pro rata |
|---|---|---|---|---|---|
| Basic → `basic` | earning | input | `base_salary` | on | on |
| Housing → `housing` | earning | formula | `pct(basic, 20)` | on | off |
| Transport → `transport` | earning | amount | `2000` | on | on |
| SSHFC employee → `sshfc_employee` | deduction | formula | `pct(basic, 5)` | | |
| SSHFC employer → `sshfc_employer` | employer | formula | `pct(basic, 10)` | | |

SSHFC's 5% and 10% are **not verified** against SSHFC or the Act: check them before paying anyone.

**4. Structure** (Salary structures → New): code `GM-STAFF`, version `2025-01`, currency `GMD`, components in the
order above; Rule `gm.paye.2025_r2`; How it is worked out: *GRA's printed monthly tax table*; Charged on: *Gross pay*.

**5. Assign** her department to `GM-STAFF` from 2025-01-01.

**6. Pay run** (Payroll → New pay run): January 2025, 2025-01-01 to 2025-01-31. **Calculate**.

**Her payslip:**

| Line | Kind | How | GMD |
|---|---|---|---|
| Basic | earning | 25,000 × 31 / 31 days | 25,000.00 |
| Housing | earning | 20% of basic | 5,000.00 |
| Transport | earning | fixed, × 31 / 31 | 2,000.00 |
| SSHFC employee | deduction | 5% of basic | 1,250.00 |
| Income tax | deduction | GRA table on 32,000 | 6,833.33 |
| **Net pay** | | 32,000 − 8,083.33 | **23,916.67** |
| SSHFC employer | employer | 10% of basic | 2,500.00 |

Income tax: 32,000 is the top of its D5 row, so the table and the formula agree: 384,000 a year → 5,000 + 25% ×
308,000 = 82,000 → 6,833.33 a month. For pay between rows the table gives up to D1.25 more (see
[Tax rules and salary structures](tax_rules.md)).

**If she had joined on 2025-01-17:** 15 of 31 days. Basic 25,000 × 15 / 31 = 12,096.77; housing 2,419.35; transport
967.74; gross 15,483.86, and the tax and SSHFC follow from those.

**7. Approve** (someone other than whoever made the run), download the **bank file**, then mark it **paid**. She sees
her payslip in **My payslips** once the run is approved.

## When something is wrong

| Message on a person | What to do |
|---|---|
| No pay is set in their employment terms | Give them a wage in HR. |
| Their pay is not in GMD, the currency of the salary structure | Their wage's currency and the structure's must match. |
| Their employment is resigned but has no end date | Set their leaving date in HR. |
| This employee is not in the directory | They were removed from HR; take them off the structure. |
| A formula error naming a component | Open the component: a code in capitals, a code not in the structure, or a component listed before one it reads. |
| Deductions are more than gross | Expected for that person? Make a version of the structure that holds net at zero, or fix the deduction. |

Fix the cause and **Recalculate**. A run with errors cannot be approved.

## What there is no page for yet

These work through the API but have no screen:

- putting **one person** on a structure (`assign_structure`), or many at once by list (`bulk_assign_structure`);
- giving a person **values on their assignment**, or **one-off inputs for a run** (`set_run_input`);
- **tags** on a component other than `taxable`;
- a structure from components, **two rules**, or **tax slabs** (`compose_structure`);
- a **package simulation** (what a wage comes to, `simulate_package`).

See also [Tax rules and salary structures](tax_rules.md), [Pay runs](README.md) and [My payslips](my_payslips.md).
