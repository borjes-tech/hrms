# HR Configuration (`hr_config`)

## Purpose

One Apps tile (`/hr/config`) for HRMS setup, so day-to-day apps stay free of admin screens. Thin UI over setup functions owned by sibling plugins. Rust → WASM.

## Dependencies

`hr`. Optional: `hr_leave`, `hr_attendance`, `hr_payroll`, `hr_recruitment`, `hr_onboarding`, `hr_career`, `hr_documents`, `hr_enrollment`.

## Models

None. Every record belongs to the plugin that owns it.

## Design

- **Forwarding:** the `forward!` table in `src/lib.rs` re-exposes a setup handler of an owning plugin under the same name (for example `list_pay_components` → `hr_payroll`). To add a setup screen, add its handler to that table and a page in `pages/`.
- **Area detection:** `installed_areas` and the `has_hr_*` handlers say which optional plugins are installed, so the home page and sidebar show only areas that exist.
- Leave types have explicit handlers (`list_all_leave_types`, `get/create/update_leave_type`) that list active and inactive types.
- Setup areas: leave, attendance, payroll (components, periods, structures, tax rules and rule packs, exemptions), banks and branches, work locations, cost centres, grades, letter templates, departures, recruitment, HR settings.
- Authority is checked by the owning plugin, not here. The tile itself needs `hr.hr_manager`.

## Functions, commands, events

**Handlers:** forwarded setup handlers (see the `forward!` table), `installed_areas`, `has_hr_*`, leave-type CRUD.

**Events:** none. **Schedule:** none.

## Roles

None of its own; the app is limited to `hr.hr_manager`. Each owning plugin applies its own role checks to the forwarded call.

## Boundaries

Stores nothing and holds no rules. A missing optional plugin hides its area; it is not an error. Task-oriented guides are in `manuals/` (leave, attendance, payroll, careers, departures, organisation, recruitment) and `manuals/glossary.toml`.
