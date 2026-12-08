<p align="center">
  <img src="./assets/hrms.svg" alt="Aether HRMS" width="96">
</p>

<h1 align="center">Aether HRMS</h1>

<p align="center">
  <strong>Hire, onboard, schedule, pay, develop and offboard your people from one modular system.</strong><br>
  26 plugins on the Aether platform. Install the whole suite, or only the parts you need.
</p>

---

## Why teams choose it

| | |
|---|---|
| **Pay you can explain** | Every payslip records the salary structure and rule-pack edition it came from, and can be explained line by line. A second person approves each run. A closed period cannot be re-run. |
| **Built for more than one country** | 33 tax and contribution rule packs for 15 countries (Bangladesh, Egypt, Ghana, The Gambia, Hong Kong, Indonesia, India, Kenya, Morocco, Malaysia, Nigeria, Pakistan, Senegal, Türkiye, Uganda). Each pack carries its source and its own tests, and shows whether it has been verified. |
| **History you can trust** | Employment terms are dated. Leave, custody, loan, benefit and grievance records are append-only ledgers, so you can show who had what, and when. |
| **Approvals that don't get lost** | One inbox lists everything waiting on a person across leave, loans, expenses, travel, benefits, attendance and timesheets. |
| **Private by design** | Sensitive personal data is split from the employee record. Grievances are confidential, with investigators checked for conflicts of interest. |
| **Modular** | Each plugin has its own data, roles and design doc. Turn on recruitment without payroll, or payroll without loans. |

Several companies in one organization: each keeps its own data. See [the multi-company standard](../../docs/MULTI_COMPANY.md).

## What it covers

**People and organisation**
Employees with dated employment history, departments, jobs and seat-based positions, grade ladders, cost centres and work locations. Codes for departments, jobs and positions are made from the name (Quality Assurance becomes `qa`).
New hires fill in their own details from an emailed link, and HR approves before the employee is created.

**Time and absence**
Shifts, rotations, clock-in and clock-out punches (including kiosk PIN), daily attendance with corrections and overtime. Leave types, balances kept as a running record, requests, approver routing and plans. Timesheets against projects with cost.

**Pay**
Salary structures with exact-decimal formulas, calculated by the Swift payroll engine in parallel batches. Pay periods with a lock, approval by a second person, correction runs that report only the difference, bank files (CSV and ISO 20022), payroll registers in Excel, payslip emails, and employee self-service for payslips and tax declarations.
Compensation covers adjustments, awards, withholding and gratuity. Staff loans deduct through payroll within a cap.

**Hiring and growth**
Openings, applications, interviews, feedback and offers that end in a hire. Referrals with a tenure-gated bonus. Workforce plans and requisitions. Onboarding and offboarding checklists, with a departure that closes only when the checklist is clear. Appraisal cycles, goals, blind reviews and skills. Promotions, transfers and pay changes through approval, with letters. Training courses, sessions, waiting lists, certificates and budgets.

**Benefits and costs**
Benefit plans with yearly limits and claims. Group health insurance with insurers, policies, enrolments, preauthorisations, claims and premiums through payroll. Expense reports and advances. Business travel with per-diem policy and two-level approval.

**Company property and compliance**
Equipment and vehicles with a permanent custody history. Fleet with fuel, trips and service dates. Identity documents with expiry dates, emergency contacts, and bank accounts with a salary split. Confidential grievance cases with deadlines, escalation and a permanent log.

**Assistant**
Answers questions about HR policy from the documents HR uploads. Other plugins expose their own functions to it.

## The plugins (26)

### Core and setup

| Plugin | What it does | Design |
|---|---|---|
| [`hr`](./hr) | People, org tree, jobs, positions, grades, dated employment | [design](./hr/docs/design.md) |
| [`hr_config`](./hr_config) | One setup app for HR defaults, leave, attendance and payroll | n/a |
| [`hr_enrollment`](./hr_enrollment) | New hires enrol themselves by emailed link; HR approves | [design](./hr_enrollment/docs/design.md) |
| [`hr_approvals`](./hr_approvals) | One inbox over every plugin's waiting requests | n/a |
| [`hr_assistant`](./hr_assistant) | Policy questions answered from uploaded documents | n/a |

### Time and absence

| Plugin | What it does | Design |
|---|---|---|
| [`hr_attendance`](./hr_attendance) | Shifts, punches, days, corrections, overtime | [design](./hr_attendance/docs/design.md) |
| [`hr_leave`](./hr_leave) | Leave types, ledger, requests, plans | [design](./hr_leave/docs/design.md) |
| [`hr_timesheet`](./hr_timesheet) | Hours against projects, approval, cost summary | n/a |
| [`hr_workforce`](./hr_workforce) | Staffing plans and hiring requisitions | [design](./hr_workforce/docs/design.md) |

### Pay and money

| Plugin | What it does | Design |
|---|---|---|
| [`hr_payroll`](./hr_payroll) | Salary structures, batched pay runs, payslips, rule packs | [design](./hr_payroll/docs/design.md) |
| [`hr_compensation`](./hr_compensation) | Adjustments, awards, withholding, gratuity, period lock | [design](./hr_compensation/docs/design.md) |
| [`hr_benefits`](./hr_benefits) | Plans, accrual ledger, claims | [design](./hr_benefits/docs/design.md) |
| [`hr_insurance`](./hr_insurance) | Group health insurance end to end | [design](./hr_insurance/docs/design.md) |
| [`hr_loan`](./hr_loan) | Staff loans, schedules, payroll deductions | [design](./hr_loan/docs/design.md) |
| [`hr_expense`](./hr_expense) | Expense reports and advances | [design](./hr_expense/docs/design.md) |
| [`hr_travel`](./hr_travel) | Trips, per-diem policy, advance to expense report | [design](./hr_travel/docs/design.md) |

### Hiring, growth and exit

| Plugin | What it does | Design |
|---|---|---|
| [`hr_recruitment`](./hr_recruitment) | Openings, applications, interviews, offers | [design](./hr_recruitment/docs/design.md) |
| [`hr_referral`](./hr_referral) | Referrals and tenure-gated bonus | [design](./hr_referral/docs/design.md) |
| [`hr_onboarding`](./hr_onboarding) | Join and leave checklists, exit interview, settlement | [design](./hr_onboarding/docs/design.md) |
| [`hr_career`](./hr_career) | Promotions, transfers, grade ladders, letters | [design](./hr_career/docs/design.md) |
| [`hr_performance`](./hr_performance) | Cycles, goals, blind reviews, skills | [design](./hr_performance/docs/design.md) |
| [`hr_training`](./hr_training) | Courses, sessions, certificates, budgets | [design](./hr_training/docs/design.md) |

### Property, documents and compliance

| Plugin | What it does | Design |
|---|---|---|
| [`hr_documents`](./hr_documents) | Identity documents, emergency contacts, bank split | [design](./hr_documents/docs/design.md) |
| [`hr_assets`](./hr_assets) | Custody ledger for equipment and vehicles | [design](./hr_assets/docs/design.md) |
| [`hr_fleet`](./hr_fleet) | Company vehicles, fuel and trip logs, services | n/a |
| [`hr_grievance`](./hr_grievance) | Confidential cases, deadlines, permanent log | [design](./hr_grievance/docs/design.md) |

## Payroll at a glance

1. **Structures:** a payroll administrator keeps salary structures under *Payroll → Salary structures*. A structure is never edited. A change is a new version, so old payslips stay reproducible. Retiring one stops new assignments only.
2. **Assignments:** each person is on one structure at a time, or a whole department can be assigned at once.
3. **Runs:** a clerk creates a run for an open period and calculates it. The run is reviewed (changes against last time, missing bank accounts) and approved by someone other than its maker.
4. **Outputs:** payslips, bank files, the register in Excel and payslip emails. An approved run announces its totals for accounting.
5. **Corrections:** a correction run is approved like any other and announces only the difference.

## Works with accounting

`hr_payroll` and `hr_expense` announce approved runs and reports as events. They never post journals themselves.
In the accounting workspace, [`gl_hrms`](../accounting/gl_hrms) listens for `hr_payroll.payroll_run_approved` and `hr_expense.report_approved` and posts to the ledger. Install `gl` and `gl_hrms` when you use both suites. Design: [gl_hrms/docs/design.md](../accounting/gl_hrms/docs/design.md).

## Getting started

Install the **base** workspace first, or let dependency install pull it in: `currency`, `country`, `party`, `company`, and `calendar` where linked.

```text
base:  currency → country → party → company (+ calendar)

hr
hr_compensation
hr_leave           (hr, calendar, hr_compensation)
hr_attendance      (hr, calendar, hr_leave)
hr_documents
hr_enrollment      (hr, party, country)
hr_payroll         (hr, hr_leave, hr_attendance, hr_compensation, hr_documents; hr_loan optional)
then, in any order: hr_assets, hr_loan, hr_benefits, hr_insurance, hr_performance, hr_career,
hr_expense, hr_travel, hr_recruitment, hr_referral, hr_workforce, hr_training, hr_grievance,
hr_onboarding, hr_timesheet, hr_fleet, hr_approvals, hr_assistant, hr_config
```

Each plugin's `plugin.toml` lists its own `dependencies`, so the installer resolves the order. Upgrading `hr_payroll` loads the shipped rule packs. The members of the workspace are declared in [`workspace.toml`](./workspace.toml).

## Documentation

- **Design:** each plugin keeps its design next to its code, in `<plugin>/docs/design.md`.
- **User manuals:** `<plugin>/manuals/` holds the end-user guides and glossary terms that appear in the app.
- **Walk-through:** [`TESTING.md`](./TESTING.md) is the order to check a new install, from people through payroll to the other plugins.

## Status

Version 0.0.1. The walk-through in [`TESTING.md`](./TESTING.md) is how to confirm a fresh install on your own instance before relying on it. Payroll rule packs show whether each one has been verified against its published source. Check this for your country before a live run.
