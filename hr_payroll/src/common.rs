//! Helpers shared by the parts of the plugin.

pub use aether_sdk::records::{id_of, require, text, today, Record};

use aether_sdk::dates::{parse_date, NaiveDate};
use aether_sdk::decimal::Decimal;
use aether_sdk::prelude::*;

pub const ADMIN_ROLE: &str = "hr_payroll.payroll_admin";
pub const CLERK_ROLE: &str = "hr_payroll.payroll_clerk";
pub const APPROVER_ROLE: &str = "hr_payroll.payroll_approver";
pub const FINANCE_ROLE: &str = "hr_payroll.payroll_finance";

fn holds_any(roles: &[&str]) -> Result<bool> {
    let context = context::current()?;
    Ok(roles.iter().any(|r| context.has_role(r)))
}

pub fn require_admin() -> Result<()> {
    context::current()?.require_role(ADMIN_ROLE)
}

/// Prepares runs and their inputs: a clerk, or an administrator.
pub fn require_clerk() -> Result<()> {
    if holds_any(&[CLERK_ROLE, ADMIN_ROLE])? { Ok(()) } else { Err(Error::msg(format!("you need the role `{CLERK_ROLE}` to do this"))) }
}

pub fn require_approver() -> Result<()> {
    context::current()?.require_role(APPROVER_ROLE)
}

pub fn require_finance() -> Result<()> {
    if holds_any(&[FINANCE_ROLE, ADMIN_ROLE])? { Ok(()) } else { Err(Error::msg(format!("you need the role `{FINANCE_ROLE}` to do this"))) }
}

pub fn require_payroll_staff() -> Result<()> {
    if holds_any(&[CLERK_ROLE, ADMIN_ROLE, APPROVER_ROLE, FINANCE_ROLE])? { Ok(()) } else { Err(Error::msg("this is for payroll staff")) }
}

pub fn today_date() -> Result<NaiveDate> {
    parse_date(&today()?)
}

pub fn actor() -> Result<Option<String>> {
    Ok(context::current()?.actor.id)
}

pub fn my_employee() -> Result<Option<Record>> {
    plugins::call("hr", "my_employee", &json!({}))
}

pub fn int(record: &Record, field: &str) -> i64 {
    record.get(field).and_then(Value::as_i64).unwrap_or(0)
}

/// An engine amount (any scale) as a ledger-style decimal of two digits; refuses digits that would be lost.
pub fn money(text: &str) -> Result<Decimal> {
    Decimal::parse(text)?.with_scale(2)
}

/// A code made from a name (lower-case, as payroll codes are): letters, digits and `_` ("Human Resources" → `human_resources`). Codes are made, not typed.
pub fn code_from(name: &str) -> String {
    let mut code = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            code.push(c.to_ascii_lowercase());
        } else if !code.is_empty() && !code.ends_with('_') {
            code.push('_');
        }
    }
    code.truncate(30);
    let code = code.trim_end_matches('_');
    if code.is_empty() { "item".to_string() } else { code.to_string() }
}

/// The code for a new `model` row: the one given (imports, demo data, rule packs), else one made from
/// `name`, with `_2`, `_3`… while that is taken.
pub fn new_code(model: &str, given: Option<&str>, name: &str) -> Result<String> {
    if let Some(code) = given.map(str::trim).filter(|c| !c.is_empty()) {
        return Ok(code.to_string());
    }
    let base = code_from(name);
    let mut code = base.clone();
    let mut n = 1;
    while db::count(model, aether_sdk::db::Filter::eq("code", code.as_str()))? > 0 {
        n += 1;
        code = format!("{base}_{n}");
    }
    Ok(code)
}

/// The company a run is for: the one asked for (it must exist), else the default company. `None` when there
/// is no company to name, such as an organisation that has not set one up.
pub fn run_company(given: Option<&str>) -> Result<Option<String>> {
    if let Some(id) = given.map(str::trim).filter(|c| !c.is_empty()) {
        let found: Option<Record> = plugins::call("company", "get_company", &json!({ "id": id }))?;
        return match found {
            Some(company) => Ok(Some(id_of(&company)?.to_string())),
            None => Err(Error::msg("there is no such company")),
        };
    }
    let default: Option<Record> = plugins::call("company", "get_default_company", &json!({})).ok().flatten();
    default.map(|c| id_of(&c).map(str::to_string)).transpose()
}

/// Of these employees, the ones who belong to the company. People with no company of their own count as
/// the default company's.
pub fn only_company(ids: Vec<String>, company: &str) -> Result<Vec<String>> {
    let key = |id: &str| id.rsplit(':').next().unwrap_or(id).to_string();
    let default: Option<Record> = plugins::call("company", "get_default_company", &json!({})).ok().flatten();
    let is_default = default.as_ref().and_then(|c| id_of(c).ok()).is_some_and(|d| key(d) == key(company));
    let mut kept = Vec::new();
    for chunk in ids.chunks(300) {
        let belong: Vec<String> = plugins::call("hr", "employees_in_company", &json!({ "employees": chunk, "company": company, "is_default": is_default }))?;
        kept.extend(chunk.iter().filter(|id| belong.iter().any(|b| key(b) == key(id))).cloned());
    }
    Ok(kept)
}

handler! {
    /// Sidebar `menu_when`: the pages that need an employee record show only for an account linked to one.
    fn has_employee(_: Option<Value>) -> bool {
        Ok(my_employee()?.is_some())
    }
}
