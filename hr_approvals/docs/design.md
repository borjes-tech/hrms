# Approvals inbox (`hr_approvals`)

## Purpose

One list of everything waiting on the caller's decision across HR, plus the personal start page (`/hr/start`) and a manager's team board. Owns no data and decides nothing itself. Rust → WASM.

## Dependencies

`hr`. Optional (asked only if installed): `hr_leave`, `hr_loan`, `hr_expense`, `hr_travel`, `hr_benefits`, `hr_attendance`, `hr_timesheet`, `hr_payroll`, `hr_onboarding`, `hr_documents`, `hr_career`, `hr_grievance`, `hr_training`.

## Models

None. Everything is asked of the owning plugin at the moment of the request, as the caller, so visibility is decided where the data lives.

## Design

- **`SOURCES`** (in `src/lib.rs`) lists, in fixed order, the kind label, plugin, "waiting for me" function and decision page. **`DECIDE`** lists the approve/reject function for each source in the same order. An inbox row key is `<source index>:<record id>`; **the order of both tables must not change** or existing keys point at the wrong plugin. Append new sources at the end.
- Approve calls `{ id }`; reject calls `{ id, note, approve: false }`, which suits both reject-style and decide-style functions. The owning plugin enforces its own rules (approver ≠ requester and so on).
- A plugin that is missing or fails to answer is named in `unavailable`, not hidden and not an error.
- The **team board** (`src/team.rs`) shows who is in, who is away (next 14 days), upcoming events (30 days), and what waits on the manager, for up to 500 people. Figures come from `hr`, `hr_leave` and `hr_attendance`; one that cannot answer is left out instead of blanking the board. Nothing is stored.
- The **landing board** (`src/landing.rs`) gives HR staff counts of pending actions.

## Functions, commands, events

**Handlers:** `my_hr_home`, `approvals_inbox`, `approve_inbox_item`, `reject_inbox_item`, `approvals_count`, `team_board`, `team_board_drill`, `landing_header`, `landing_board`, `has_employee`.

**AI tool:** `approvals_inbox`.

**Events:** none. **Schedule:** none.

## Roles

None of its own. A person sees what waits on them; the team board needs people reporting to them (`manages_people`); the landing board needs HR staff.

## Boundaries

Does not store, copy or decide any request. Adding a request type means adding it to its own plugin and appending it to `SOURCES` and `DECIDE`.
