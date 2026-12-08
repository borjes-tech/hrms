# Importing files into HR

The lists of these models offer **Import** (the kernel's Import screen; see the kernel page *Import and export*).
Each row goes through the same function as the plugin's own form, so an import checks and does exactly what the
forms do.

| Model | List | A new row | A matched row (by the key chosen on the screen) | Undo |
|---|---|---|---|---|
| employee | Employees | hired: `hire_employee` (directory person, employee number, first terms and pay, private details, `employee_hired`) | changed as the edit form changes it: identity, private details, and placement and pay as new terms from today | `undo_import_employee`: terms, private details and employee removed, directory person archived |
| employment | Employment terms | new terms from `date_from`: a pay rise, a transfer (`add_employment`) | `update_employment` | `undo_import_employment` (`remove_employment`) |
| department, job, position, grade, work_location | their lists | `create_*` | `update_*` | the record is deleted |

The employee import takes columns that are not fields of `employee`: the person's names, `contact_email` and
`phone` (the directory record), the pay and contract terms (`wage`, `currency`, `pay_frequency`, `grade`, ...)
and the private details. `party` and `employee_no` are filled by the hire, so a file need not give them.

**Salary.** Pay at hire is a column of the employee import. Pay changes later are employment terms: import a file
with `employee`, `date_from` and `wage` (and `reason`) on the Employment terms list. Only an HR manager may set
pay, as on the forms.

**Dry runs.** A department, job, position, grade, work location or terms row is checked by the same function, with
its writes taken back. A new employee is checked without being written (names, company and department, photo,
dates, phone country): the steps of a hire need the records written before them, so their own checks (the
seat, the rank rule) run in the real import and a failing row is reported there and leaves nothing behind.

Import in an order that lets links be found by name: grades and work locations, departments, jobs, positions,
employees, then employment terms.
