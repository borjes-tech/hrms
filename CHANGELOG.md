# Changelog

Notable changes to the HRMS plugins, newest first. Dates are commit dates.

## 2026-12-25

- 2026-12-25: `hr` 0.6.0: record pickers and the employee list find a person by the beginning of any word of the name; pickers show the best matches first. An index on name and status keeps the list sorted by name fast. Needs Aether 0.6.0.
- 2026-12-25: `hr_recruitment` 0.1.4: fix: adding a candidate by name and email failed. It now takes the person with that email address, or adds them to the directory.

## 2026-12-12
- `hr_reports` 0.1.0 (new): one app for HR reports. Other plugins list pages in it with `menu_app="hr_reports"` and add a tab with `extends="/hr/reports"`.
- `hr` 0.5.0: eight reports (headcount, workforce mix, new joiners, leavers, probation and contracts ending, birthdays, open positions), an Employment history tab on the employee, and more ways to group the employee list. `employment_history` accepts a bare employee id.
- `hr_insurance` 0.2.0: four reports (claims by status and by provider, premiums not yet deducted, staff without cover); reports are listed in HR Reports.
- `hr_payroll` 0.2.0: a payslip opens in a dialog with its lines; the pay run's figures moved to a Summary tab; rule lists and pages show only the packs of the current company's country. Opening a salary structure no longer fails.
- `hr_config` 0.2.0: a Salary structures tile; the empty rule lists say they follow the company's country.
- `hr_enrollment` 0.1.1: searching the enrolment list no longer fails when the page sends both `q` and `text`.
- `hr_loan` 0.2.1: the Loans section on an employee's page finds that person's loans.
- `hr_onboarding` 0.2.1: listing onboarding runs for one employee accepts the bare id the employee page sends.

## 2026-12-08
- `tests/hr_e2e.py`: hiring across departments, plain messages, and a pay run paged through to the last payslip.
- `hr` 0.4.2: employee numbers are counted per department or employment type only when the pattern prints them (`EMP-{number}` is one series, so two departments no longer both hand out EMP-0001), and a number already in use is skipped. Database and kernel errors are logged and no longer shown to people.
- `hr_payroll` 0.1.3: the pay run's Payslips tab pages through every payslip (50 a page) instead of showing the first 50.
- `hr_attendance` 0.2.3: `get_shift` and `get_location` take a typed `id`. A missing id is refused as for every other `get_*`, and an empty one finds nothing, instead of a database error ("plugin invocation failed" in Configurations).
- `hr_payroll` 0.1.2: a formula that names a component in capitals (`BASIC` for `basic`) is refused when the component is created or changed, and `compose_structure` says which word to fix instead of the engine's "is not a component". `assign_structure` (and the simulator) accept a structure's record id as well as its code.
- `hr` 0.4.1: adding terms on a day that already has terms says so plainly, without the database index message.

## 2026-12-02
- Sync of pending work across the plugins: page and plugin updates, per-plugin `manuals/`, reject pages for approvals, attendance and career, tax rule pages in `hr_config`, and agent/editor config files.
- Removed `employee_personal`, `employee_bank` and `employee_contacts` pages.

## 2026-11-07
- Addressed CodeRabbit review feedback.

## 2026-11-06
- Added jobs, overviews and approvals pages; folded Employee Enrollment into the Human Resources tile.
- `hr_payroll`: payslip lines kept as compact amounts, components summed once per batch.

## 2026-11-05
- Plugin descriptions rewritten in plain language.

## 2026-10-31
- Updated plugin logos, models and pages; added new features.

## 2026-10-30
- Launcher-style tiles on the HR and HR Configuration pages.
- Hire purchase loans tied to custody assets.

## 2026-10-19
- `hr_career`: letter management.

## 2026-10-16
- Employee number rules and expanded HR configuration.
- Phone support in HR and HR documents.
- Cost center and work location management.
- Home pages and routing for HR and HR Configuration.
- Bank and branch management in HR documents.
- Menu group icons on HR pages.
- New HRMS plugins and settings management.

## 2026-10-15
- New employee features and assets in HR modules.

## 2026-10-14
- Icons on HR pages for navigation.

## 2026-10-13
- `hr_config` plugin with leave type management.

## 2026-10-12
- `hr_payroll`: design documentation and model updates.

## 2026-10-08
- `hr_assets`: asset management module with custody.

## 2026-10-06
- Payroll salary structure management.

## 2026-10-05
- Recruitment opening management.

## 2026-07-08
- README and workspace configuration for the HRMS addon.

## 2026-07-07
- Initial commit.
