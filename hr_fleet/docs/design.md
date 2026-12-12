# Company vehicles (`hr_fleet`)

## Purpose

Vehicles, who holds them, fuel and trip logs, and services with their next due date. Rust → WASM.

## Dependencies

`hr`. Data is isolated per company (`company.company`).

## Models

| Model | Role |
|---|---|
| `flt_vehicle` | Plate, make, model, year, kind (car, van, truck, motorbike, other), status (active, maintenance, retired), odometer, notes |
| `flt_assignment` | Which employee holds a vehicle, from/to date, state |
| `flt_log` | Fuel, trip, toll or other entry: date, odometer, litres, cost |
| `flt_service` | Maintenance, repair, inspection, tyres, insurance or other: date, odometer, cost, vendor, next due |

## Design

- **One holder at a time.** Assigning a vehicle ends the previous assignment the same day. A retired vehicle cannot be assigned, and assigning to the current holder is refused.
- **The odometer never goes down.** Logs and services carry a reading; a lower reading than the vehicle's is refused as a mistake, and a higher one raises the vehicle's reading.
- People log only for a vehicle they hold. A person hands back their own vehicle; a fleet administrator may hand back anyone's.
- A service may name `next_due`; `services_due_soon` lists those due within N days (default 30).
- **Leavers:** the plugin listens to `hr.employee_status_changed`; a leaver's assignments end on their last day.
- Money is a non-negative decimal; a negative value is refused.

## Functions, commands, events

**Handlers:** `create_vehicle`, `update_vehicle`, `get_vehicle`, `list_vehicles`, `assign_vehicle`, `return_vehicle`, `my_vehicles`, `list_assignments`, `log_vehicle_use`, `list_vehicle_logs`, `record_service`, `list_services`, `services_due_soon`, `on_employee_status_changed`, `has_employee`.

**Events listened:** `hr.employee_status_changed`. **Emitted:** none. **Schedule:** none.

## Roles

| Role | Use |
|---|---|
| `fleet_admin` | Keeps vehicles, assigns them, records services |

## Boundaries

No fuel-card integration, route tracking, or expense posting: costs are recorded, not paid or booked to accounts.
