# Timesheets (`hr_timesheet`)

## Purpose

Hours logged against projects, approved by the manager, summarised by project with cost. Rust → WASM.

## Dependencies

`hr`. Data is isolated per company (`company.company`).

## Models

| Model | Role |
|---|---|
| `ts_project` | Code, name, cost per hour, active flag |
| `ts_entry` | Employee, project, work date, hours, task, note, state (draft, submitted, approved, rejected), decided by, decision note |

## Design

- **Logging:** hours are above 0 and at most 24, for a day that has come (no future days), on an open project, and a person's hours for one day never total more than 24.
- **Flow:** draft → submitted → approved or rejected. Only a draft or rejected entry can be submitted again; only your own entry can be submitted or deleted.
- **Deciding:** the owner's manager or a timesheet administrator decides; **never the owner**. Rejection needs a reason. An **approved entry is final**.
- **Summary:** `hours_by_project { from, to, project? }` totals hours and cost (hours × the project's cost per hour).
- Project codes are generated from the name when not given and must be unique.

## Functions, commands, events

**Handlers:** `create_ts_project`, `list_ts_projects`, `log_hours`, `submit_hours`, `delete_hours`, `approve_hours`, `reject_hours`, `my_timesheet`, `timesheets_waiting_for_me`, `hours_by_project`, `has_employee`.

**Events:** none. **Schedule:** none.

## Roles

| Role | Use |
|---|---|
| `timesheet_admin` | Keeps projects, approves anyone's hours, sees every summary |

## Boundaries

No billing or invoicing, no payroll link, and no timers. `hr_approvals` lists `timesheets_waiting_for_me` in the manager's inbox.
