//! Salary structures, who is on which, and one-off inputs for a run.

use aether_sdk::dates::{format_date, parse_date};
use aether_sdk::prelude::*;
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

use sp_engine::{Compiled, Kind, PackChecks, RulePack, Structure};

use crate::common::{id_of, require, require_admin, require_clerk, require_payroll_staff, text, Record};
use crate::rules::{assignments_overlap, FIXED_FOR_A_RUN, RESERVED_INPUTS};

#[derive(Deserialize)]
pub(crate) struct NewStructure {
    pub(crate) code: String,
    pub(crate) version: String,
    pub(crate) name: String,
    pub(crate) definition: Value,
    /// Rule packs (tax, social security) the structure uses as components.
    #[serde(default)]
    pub(crate) packs: Vec<PackUse>,
}

#[derive(Deserialize)]
pub(crate) struct PackUse {
    /// The pack's id, such as `gm.paye.2025`: one edition, so a payslip can be reproduced.
    pub(crate) pack: String,
    /// The component's id and label in the structure.
    pub(crate) id: String,
    pub(crate) label: String,
    /// `deduction`, `earning` or `employer`.
    pub(crate) kind: String,
    /// For each input of the pack, a formula of the structure that gives it (`taxable`, `total("pensionable")`).
    pub(crate) arguments: BTreeMap<String, String>,
    #[serde(default)]
    pub(crate) tags: Vec<String>,
    /// For each option the pack offers (`method`: `formula` or `table`, say), the choice; the rest take the default.
    #[serde(default)]
    pub(crate) options: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct ImportPack {
    description: Value,
    expression: String,
    /// The CSV text of each reference table the description declares, by the file name it gives.
    #[serde(default)]
    tables: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Setting {
    allow_unverified_rules: bool,
    #[serde(default)]
    periods_per_year: Option<i64>,
    #[serde(default)]
    require_open_period: Option<bool>,
    #[serde(default)]
    email_payslip: Option<bool>,
    #[serde(default)]
    count_pending_declarations: Option<bool>,
    #[serde(default)]
    pay_suspended: Option<bool>,
    /// The company account salaries are paid from (used in the bank payment file).
    #[serde(default)]
    payer_name: Option<String>,
    #[serde(default)]
    payer_iban: Option<String>,
    #[serde(default)]
    payer_bic: Option<String>,
    /// Who may approve a run (user ids); empty means anyone holding the approver role.
    #[serde(default)]
    approver_users: Option<Vec<String>>,
    /// The person who approved a run may not also record its payment (on unless switched off).
    #[serde(default)]
    approver_cannot_pay: Option<bool>,
    /// How many different people approve a run: 1 or 2.
    #[serde(default)]
    required_approvals: Option<i64>,
}

#[derive(Deserialize)]
pub(crate) struct Assign {
    pub(crate) employee: String,
    /// The structure's code; its newest active version, or the one named in `version`.
    pub(crate) structure: String,
    #[serde(default)]
    pub(crate) version: Option<String>,
    pub(crate) valid_from: String,
    #[serde(default)]
    pub(crate) valid_to: Option<String>,
    #[serde(default)]
    pub(crate) variables: Option<serde_json::Map<String, Value>>,
}

#[derive(Deserialize)]
struct EndAssignment {
    id: String,
    valid_to: String,
}

#[derive(Deserialize)]
struct RunInput {
    run: String,
    employee: String,
    variables: serde_json::Map<String, Value>,
}

#[derive(Deserialize)]
struct Code {
    code: String,
}

#[derive(Deserialize)]
struct NewVersion {
    /// The structure this version is made from.
    id: String,
    version: String,
    name: String,
    /// The definition as JSON text, as a form sends it.
    definition: String,
}

#[derive(Deserialize)]
struct Id {
    id: String,
}

#[derive(Deserialize, Default)]
struct ForEmployee {
    #[serde(default)]
    employee: Option<String>,
}

fn sha_hex(text: &str) -> String {
    Sha256::digest(text.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn new_structure(input: NewStructure) -> Result<Record> {
    require_admin()?;
    let mut structure: Structure = serde_json::from_value(input.definition).map_err(|e| Error::msg(format!("the definition: {e}")))?;
    structure.id = input.code.clone();
    structure.version = input.version.clone();
    let mut used = Vec::new();
    for usage in &input.packs {
        let record = db::find::<Record>("pay_rule_pack").filter("pack_id", usage.pack.as_str()).filter("is_active", true).first()?.ok_or_else(|| Error::msg(format!("there is no rule pack `{}`", usage.pack)))?;
        let mut pack = RulePack::parse(&record["description"].to_string(), text(&record, "expression").unwrap_or_default()).map_err(|e| Error::msg(e.to_string()))?;
        load_pack_tables(&mut pack, &record["tables"])?;
        let chosen = pack.choices(&usage.options).map_err(|e| Error::msg(e.to_string()))?;
        let pack = pack.choose(&usage.options).map_err(|e| Error::msg(e.to_string()))?;
        if pack.info.currency != structure.currency {
            return Err(Error::msg(format!("the rule pack `{}` is in {}, the structure in {}", usage.pack, pack.info.currency, structure.currency)));
        }
        let kind = match usage.kind.as_str() {
            "deduction" => Kind::Deduction,
            "earning" => Kind::Earning,
            "employer" => Kind::Employer,
            _ => return Err(Error::msg("a rule pack's component is a deduction, an earning or an employer cost")),
        };
        let (constants, mut component) = pack
            .as_component(&usage.id, &usage.label, kind, &usage.arguments, &PackChecks::new().allow_unverified().any_date())
            .map_err(|e| Error::msg(e.to_string()))?;
        component.tags = usage.tags.clone();
        structure.constants.extend(constants);
        structure.components.push(component);
        // The table hashes say which printed table this structure was made with, so an old payslip can be re-derived.
        used.push(json!({ "pack": usage.pack, "hash": record["hash"], "verified": record["verified"], "options": chosen, "tables": pack.table_hashes() }));
    }
    // Payslips keep two digits, so a structure that rounds to anything else cannot be stored faithfully.
    if structure.rounding.digits() != 2 || structure.components.iter().any(|c| c.round.is_some_and(|r| r.digits() != 2)) {
        return Err(Error::msg("every amount is rounded to two digits: a structure that rounds otherwise cannot be stored on a payslip"));
    }
    let definition = serde_json::to_value(&structure).map_err(|e| Error::msg(e.to_string()))?;
    let hash = sha_hex(&definition.to_string());
    // Checked (compiled) by the kernel when it can: natively, without this call's fuel, and kept there for the
    // runs. Compiled here otherwise. Either way a structure that does not compile is never stored.
    if !crate::calc::check_in_kernel(&hash, &definition).map_err(|e| Error::msg(format!("the structure does not compile: {e}")))? {
        Compiled::new(&structure).map_err(|e| Error::msg(e.to_string()))?;
    }
    let outline = crate::calc::outline_of(&definition);
    let currency = structure.currency.clone();
    drop(structure);
    // Written quietly and read back without its definition: a large structure is not read into this call again.
    db::transaction()
        .create("pay_structure", &json!({
            "code": input.code, "version": input.version, "name": input.name, "currency": currency, "definition": definition, "hash": hash, "packs": used, "is_active": true,
            "outline": outline,
        }))
        .run_quiet()
        .map_err(|e| e.or("could not save the structure (this code and version may exist: a change is a new version)"))?;
    db::find::<Record>("pay_structure")
        .filter("code", input.code.as_str())
        .filter("version", input.version.as_str())
        .omit(&["definition"])
        .first()?
        .ok_or_else(|| Error::msg("the structure was saved but cannot be read back"))
}

fn import_pack(input: ImportPack) -> Result<Record> {
    require_admin()?;
    store_pack(input.description, input.expression, input.tables)
}

/// Read a pack's reference tables from the CSV text kept on its record (`{ "<file>": "<csv>" }`).
pub(crate) fn load_pack_tables(pack: &mut RulePack, stored: &Value) -> Result<()> {
    pack.load_tables(|file| stored.get(file).and_then(Value::as_str).map(|csv| csv.as_bytes().to_vec()).ok_or_else(|| "the file is not stored with the pack".to_string()))
        .map_err(|e| Error::msg(e.to_string()))
}

/// Validate a pack (it parses and its own tests pass) and keep it. Used by the admin import and by the
/// seed of the packs shipped with the plugin.
pub(crate) fn store_pack(description_json: Value, expression: String, tables: BTreeMap<String, String>) -> Result<Record> {
    // A form sends the description as text; an API call may send the object itself.
    let description_json = match description_json {
        Value::String(raw) => serde_json::from_str(&raw).map_err(|e| Error::msg(format!("the description is not valid JSON: {e}")))?,
        other => other,
    };
    let input = ImportPack { description: description_json, expression, tables };
    let description = input.description.to_string();
    let mut pack = RulePack::parse(&description, &input.expression).map_err(|e| Error::msg(e.to_string()))?;
    let stored = json!(input.tables);
    load_pack_tables(&mut pack, &stored)?;
    if let Some(extra) = input.tables.keys().find(|file| !pack.info.reference_tables.values().any(|t| &t.file == *file)) {
        return Err(Error::msg(format!("the table file `{extra}` is not declared in the pack's reference_tables")));
    }
    // The full row-by-row check of a table against the formula is `check-rules` in the engine, run before a pack ships:
    // here it would spend a call's whole fuel budget. The pack's own tests are spot checks of the same table.
    let results = pack.run_tests();
    if results.is_empty() {
        return Err(Error::msg("a rule pack comes with tests"));
    }
    let failures: Vec<String> = results.iter().filter_map(|(name, r)| r.as_ref().err().map(|e| format!("{name}: {e}"))).collect();
    if !failures.is_empty() {
        return Err(Error::msg(format!("the pack's own tests fail: {}", failures.join("; "))));
    }
    let info = &pack.info;
    db::create(
        "pay_rule_pack",
        &json!({
            "pack_id": info.id, "country": info.country, "kind": info.kind, "currency": info.currency, "valid_from": info.valid_from, "valid_to": info.valid_to,
            "source": info.source, "verified": info.verified, "description": input.description, "expression": input.expression, "tables": stored,
            "hash": sha_hex(&format!("{description}\n{}{}", input.expression, pack.table_hashes().values().map(|h| format!("\n{h}")).collect::<String>())), "tests": results.len(), "is_active": true,
        }),
    )
    .map_err(|e| e.or("could not save the pack (this id may exist: an edition is never changed, a new edition has a new id)"))
}

/// The rule packs a stored structure uses, with whether each was verified.
pub fn packs_of(code: &str, version: &str) -> Result<Vec<Value>> {
    let record = db::find::<Record>("pay_structure").filter("code", code).filter("version", version).first()?.ok_or_else(|| Error::msg(format!("there is no structure `{code}` {version}")))?;
    Ok(record["packs"].as_array().cloned().unwrap_or_default())
}

pub fn unverified_allowed() -> Result<bool> {
    Ok(db::find::<Record>("pay_setting").first()?.is_some_and(|s| s.get("allow_unverified_rules") == Some(&json!(true))))
}

/// How approving runs is set up: who may approve (empty: anyone with the role), whether the approver may also record
/// the payment, and how many different people approve.
pub struct ApprovalPolicy {
    pub approvers: Vec<String>,
    pub approver_cannot_pay: bool,
    pub required: i64,
}

pub fn approval_policy() -> Result<ApprovalPolicy> {
    let row = db::find::<Record>("pay_setting").first()?;
    let get = |name: &str| row.as_ref().and_then(|r| r.get(name).cloned());
    let approvers = match get("approver_users") {
        Some(Value::Array(list)) => list.iter().filter_map(Value::as_str).map(str::to_string).collect(),
        _ => Vec::new(),
    };
    Ok(ApprovalPolicy {
        approvers,
        approver_cannot_pay: get("approver_cannot_pay").and_then(|v| v.as_bool()).unwrap_or(true),
        required: get("required_approvals").and_then(|v| v.as_i64()).filter(|n| *n == 2).unwrap_or(1),
    })
}

/// Pay periods in a year (12 unless the setting says otherwise).
pub fn periods_per_year() -> Result<i64> {
    Ok(db::find::<Record>("pay_setting").first()?.and_then(|s| s.get("periods_per_year").and_then(Value::as_i64)).filter(|n| *n > 0).unwrap_or(12))
}

/// Whether suspended employees stay in pay runs (off unless the setting says so).
pub fn pays_suspended() -> Result<bool> {
    Ok(db::find::<Record>("pay_setting").first()?.and_then(|s| s.get("pay_suspended").and_then(Value::as_bool)).unwrap_or(false))
}

fn set_setting(input: Setting) -> Result<Record> {
    require_admin()?;
    if input.periods_per_year.is_some_and(|n| !matches!(n, 1 | 2 | 4 | 12 | 13 | 24 | 26 | 52)) {
        return Err(Error::msg("pay periods per year: 1, 2, 4, 12, 13, 24, 26 or 52"));
    }
    if input.required_approvals.is_some_and(|n| !matches!(n, 1 | 2)) {
        return Err(Error::msg("a run needs 1 or 2 approvals"));
    }
    let mut data = json!({ "allow_unverified_rules": input.allow_unverified_rules });
    if let Some(users) = &input.approver_users {
        data["approver_users"] = json!(users);
    }
    if let Some(b) = input.approver_cannot_pay {
        data["approver_cannot_pay"] = json!(b);
    }
    if let Some(n) = input.required_approvals {
        data["required_approvals"] = json!(n);
    }
    for (name, value) in [("periods_per_year", input.periods_per_year.map(|n| json!(n))), ("require_open_period", input.require_open_period.map(|b| json!(b))), ("email_payslip", input.email_payslip.map(|b| json!(b))), ("count_pending_declarations", input.count_pending_declarations.map(|b| json!(b))), ("pay_suspended", input.pay_suspended.map(|b| json!(b)))] {
        if let Some(value) = value {
            data[name] = value;
        }
    }
    for (name, value) in [("payer_name", &input.payer_name), ("payer_iban", &input.payer_iban), ("payer_bic", &input.payer_bic)] {
        if let Some(value) = value {
            data[name] = json!(value.trim());
        }
    }
    match db::find::<Record>("pay_setting").first()? {
        Some(existing) => db::update("pay_setting", id_of(&existing)?, &data)?.ok_or_else(|| Error::msg("the setting is gone")),
        None => db::create("pay_setting", &data),
    }
}

/// The newest active version of a structure, or the one asked for. `code` may also be a structure's record id (as the
/// pages and other answers give it): that exact version is used.
pub fn find_structure(code: &str, version: Option<&str>) -> Result<Record> {
    if code.contains(':') {
        let row = require("pay_structure", code, "salary structure")?;
        if row.get("is_active") == Some(&json!(false)) {
            return Err(Error::msg(format!("the structure `{}` is switched off", text(&row, "code").unwrap_or(code))));
        }
        if let Some(version) = version.filter(|v| text(&row, "version") != Some(*v)) {
            return Err(Error::msg(format!("that structure is version {}, not {version}", text(&row, "version").unwrap_or("?"))));
        }
        return Ok(row);
    }
    let mut find = db::find::<Record>("pay_structure").filter("code", code).filter("is_active", true).order_by("-version").limit(50);
    if let Some(version) = version {
        find = find.filter("version", version);
    }
    find.first()?.ok_or_else(|| Error::msg(format!("there is no active structure `{code}`")))
}

pub(crate) fn assign(input: Assign) -> Result<Record> {
    require_admin()?;
    let found: Option<Record> = plugins::call("hr", "get_employee", &json!({ "id": input.employee }))?;
    if found.is_none() {
        return Err(Error::msg("there is no such employee"));
    }
    let structure = find_structure(&input.structure, input.version.as_deref())?;
    let (from, to) = (parse_date(&input.valid_from)?, input.valid_to.as_deref().map(parse_date).transpose()?);
    if to.is_some_and(|t| t < from) {
        return Err(Error::msg("the assignment ends after it starts"));
    }
    for other in db::find::<Record>("pay_assignment").filter("employee", input.employee.as_str()).limit(200).all()? {
        let (of, ot) = (parse_date(text(&other, "valid_from").unwrap_or_default())?, text(&other, "valid_to").map(parse_date).transpose()?);
        if assignments_overlap(from, to, of, ot) {
            return Err(Error::msg("this person already has a salary structure in that time: end it first"));
        }
    }
    let declared: Vec<String> = crate::calc::input_names(&structure).map(str::to_string).collect();
    let variables = input.variables.unwrap_or_default();
    for name in variables.keys() {
        if RESERVED_INPUTS.contains(&name.as_str()) {
            return Err(Error::msg(format!("`{name}` is filled in by payroll, not set on a person")));
        }
        if !declared.contains(name) {
            return Err(Error::msg(format!("`{name}` is not an input of the structure `{}`", input.structure)));
        }
    }
    let mut data = json!({ "employee": input.employee, "structure": id_of(&structure)?, "valid_from": format_date(from), "variables": Value::Object(variables) });
    if let Some(to) = to {
        data["valid_to"] = json!(format_date(to));
    }
    db::create("pay_assignment", &data)
}

fn end_assignment(input: EndAssignment) -> Result<Record> {
    require_admin()?;
    let assignment = require("pay_assignment", &input.id, "assignment")?;
    let to = parse_date(&input.valid_to)?;
    if to < parse_date(text(&assignment, "valid_from").unwrap_or_default())? {
        return Err(Error::msg("it cannot end before it starts"));
    }
    db::update("pay_assignment", &input.id, &json!({ "valid_to": format_date(to) }))?.ok_or_else(|| Error::msg("the assignment is gone"))
}

fn set_input(input: RunInput) -> Result<Record> {
    require_clerk()?;
    let run = require("pay_run", &input.run, "run")?;
    if !matches!(text(&run, "status"), Some("draft" | "calculated")) {
        return Err(Error::msg("inputs change while the run is a draft or calculated, not while it is being calculated or after approval"));
    }
    for name in input.variables.keys() {
        if FIXED_FOR_A_RUN.contains(&name.as_str()) {
            return Err(Error::msg(format!("`{name}` is filled in by payroll and cannot be changed for one run")));
        }
    }
    match db::find::<Record>("pay_input").filter("run", input.run.as_str()).filter("employee", input.employee.as_str()).first()? {
        Some(existing) => {
            let mut merged = existing["variables"].as_object().cloned().unwrap_or_default();
            merged.extend(input.variables);
            db::update("pay_input", id_of(&existing)?, &json!({ "variables": Value::Object(merged) }))?.ok_or_else(|| Error::msg("the input is gone"))
        }
        None => db::create("pay_input", &json!({ "run": input.run, "employee": input.employee, "variables": Value::Object(input.variables) })),
    }
}

/// The ISO code of the organization's default country (the `country.organization` setting, declared by the
/// country plugin), or nothing before it was chosen. Only the fallback: companies have their own country.
fn org_country_code() -> Result<Option<String>> {
    Ok(aether_sdk::settings::get_text("country.organization")?.map(|code| code.to_uppercase()))
}

#[derive(Deserialize, Default)]
pub(crate) struct ForCompany {
    /// The company whose country decides; the default company when left out.
    #[serde(default)]
    company: Option<String>,
}

/// The ISO code of a company's country. Companies are in different countries, so the company decides: the one named,
/// else the default company. A company without a country falls back on the organization's default.
fn country_code_for(company: Option<&str>) -> Result<Option<String>> {
    let found: Option<Value> = match company {
        Some(id) if !id.is_empty() => plugins::call("company", "get_company", &json!({ "id": id })).ok(),
        _ => plugins::call::<Option<Value>>("company", "get_working_company", &json!({})).ok().flatten(),
    };
    let country_id = found.as_ref().and_then(|c| c.get("country")).and_then(Value::as_str).map(str::to_string);
    if let Some(id) = country_id {
        let country: Option<Value> = plugins::call("country", "get_country", &json!({ "id": id })).ok().flatten();
        if let Some(code) = country.as_ref().and_then(|c| c.get("code")).and_then(Value::as_str) {
            return Ok(Some(code.to_uppercase()));
        }
    }
    org_country_code()
}

/// The country of the company the person works in now, as packs keep it (lower case); `None` while it has none and
/// the organization has no default, in which case the rule lists show nothing.
pub(crate) fn working_country() -> Result<Option<String>> {
    Ok(country_code_for(None)?.map(|code| code.to_lowercase()))
}

/// Give every structure stored before outlines existed its outline (see `calc::outline_of`), one at a time: each
/// is its own write, so a call that stops part way is simply run again.
fn backfill_outlines() -> Result<Value> {
    let found: Vec<Record> = db::find("pay_structure").omit(&["definition"]).limit(1000).all()?;
    let mut done = 0;
    for record in found.iter().filter(|r| !r["outline"].is_object()) {
        let Some(id) = text(record, "id") else { continue };
        let full = require("pay_structure", id, "structure")?;
        db::update::<Value>("pay_structure", id, &json!({ "outline": crate::calc::outline_of(&full["definition"]) }))?;
        done += 1;
    }
    Ok(json!({ "outlined": done }))
}

handler! {
    /// Runs on upgrade: structures made before outlines existed get one.
    fn backfill_structure_outlines(_: Empty) -> Value {
        backfill_outlines()
    }

    /// The country of a company (`company`, else the one being worked in), so payroll knows which country pack applies.
    /// `country` is null until a country is chosen for the company or the organization.
    fn payroll_country(input: ForCompany) -> Value {
        require_payroll_staff()?;
        Ok(json!({ "country": country_code_for(input.company.as_deref())? }))
    }

    /// The active rule packs of a company's country (`company`, else the one being worked in); every active pack
    /// while no country is chosen, so a picker is never empty for that reason.
    fn org_rule_packs(input: ForCompany) -> Vec<Record> {
        require_payroll_staff()?;
        let active = db::find("pay_rule_pack").filter("is_active", true).order_by("pack_id").limit(200);
        match country_code_for(input.company.as_deref())? {
            // Packs keep the ISO code in lower case (`gm`); companies' countries come upper case.
            Some(code) => active.filter("country", code.to_lowercase().as_str()).all(),
            None => active.all(),
        }
    }

    /// A structure's values for its "new version" form: its code and name, the next version number, its definition as text.
    fn get_structure_for_version(input: Id) -> Record {
        require_admin()?;
        let row = require("pay_structure", &input.id, "structure")?;
        let next = text(&row, "version").and_then(|v| v.parse::<u64>().ok()).map(|n| (n + 1).to_string()).unwrap_or_default();
        Ok(json!({
            "id": input.id, "code": row["code"], "name": row["name"], "version": next,
            "definition": serde_json::to_string_pretty(&row["definition"]).map_err(|e| Error::msg(e.to_string()))?,
        }))
    }

    /// A new version of a structure: same code, the definition as edited. Its rule packs are carried over as they were.
    fn create_structure_version(input: NewVersion) -> Record {
        require_admin()?;
        let source = require("pay_structure", &input.id, "structure")?;
        let definition = serde_json::from_str(&input.definition).map_err(|e| Error::msg(format!("the definition is not valid JSON: {e}")))?;
        let made = new_structure(NewStructure { code: text(&source, "code").unwrap_or_default().to_string(), version: input.version, name: input.name, definition, packs: Vec::new() })?;
        db::update::<Value>("pay_structure", id_of(&made)?, &json!({ "packs": source["packs"] }))?;
        Ok(made)
    }

    /// Save a salary structure. A structure is never changed: a new version is a new one.
    fn create_structure(input: NewStructure) -> Record {
        new_structure(input)
    }

    /// Add a rule pack (its description and its expression). Its own tests must pass; an edition is never changed.
    fn import_rule_pack(input: ImportPack) -> Record {
        import_pack(input)
    }

    fn list_rule_packs(_: Empty) -> Vec<Record> {
        require_payroll_staff()?;
        match working_country()? {
            Some(code) => db::find("pay_rule_pack").filter("country", code.as_str()).order_by("pack_id").limit(200).all(),
            None => Ok(Vec::new()),
        }
    }

    fn retire_rule_pack(input: Id) -> Record {
        require_admin()?;
        db::update("pay_rule_pack", &input.id, &json!({ "is_active": false }))?.ok_or_else(|| Error::msg("there is no such pack"))
    }

    fn set_payroll_setting(input: Setting) -> Record {
        set_setting(input)
    }

    fn get_payroll_setting(_: Empty) -> Value {
        require_payroll_staff()?;
        let row: Option<Record> = db::find("pay_setting").first()?;
        let flag = |name: &str, default: bool| row.as_ref().and_then(|r| r.get(name).and_then(Value::as_bool)).unwrap_or(default);
        Ok(json!({
            "allow_unverified_rules": unverified_allowed()?, "periods_per_year": periods_per_year()?,
            "require_open_period": flag("require_open_period", false), "email_payslip": flag("email_payslip", false),
            "count_pending_declarations": flag("count_pending_declarations", true), "pay_suspended": flag("pay_suspended", false),
            "payer_name": row.as_ref().and_then(|r| r.get("payer_name").cloned()).unwrap_or(Value::Null),
            "payer_iban": row.as_ref().and_then(|r| r.get("payer_iban").cloned()).unwrap_or(Value::Null),
            "payer_bic": row.as_ref().and_then(|r| r.get("payer_bic").cloned()).unwrap_or(Value::Null),
            "approver_users": approval_policy()?.approvers, "approver_cannot_pay": approval_policy()?.approver_cannot_pay, "required_approvals": approval_policy()?.required,
        }))
    }

    fn retire_structure(input: Id) -> Record {
        require_admin()?;
        db::update("pay_structure", &input.id, &json!({ "is_active": false }))?.ok_or_else(|| Error::msg("there is no such structure"))
    }

    fn list_structures(_: Empty) -> Vec<Record> {
        require_payroll_staff()?;
        db::find("pay_structure").omit(&["definition"]).order_by("code").limit(200).all()
    }

    /// One structure for its page: no definition, but what it declares, whom it is on and which packs it uses.
    fn get_structure_detail(input: Id) -> Record {
        require_payroll_staff()?;
        let mut row = db::get_omitting::<Record>("pay_structure", &input.id, &["definition"])?.ok_or_else(|| Error::msg("there is no such structure"))?;
        row["can_edit"] = json!(require_admin().is_ok() && row["is_active"] != json!(false));
        row["assigned"] = json!(db::count("pay_assignment", aether_sdk::db::Filter::eq("structure", id_of(&row)?))?); // the link column needs the full `table:key`, the route gives a bare key
        row["inputs"] = json!(crate::calc::input_names(&row).collect::<Vec<_>>().join(", "));
        row["components"] = json!(crate::calc::component_kinds(&row).iter().map(|(id, kind)| format!("{id} ({kind})")).collect::<Vec<_>>().join(", "));
        row["pack_list"] = json!(row["packs"].as_array().into_iter().flatten().map(|p| format!("{} {}", p["pack"].as_str().unwrap_or_default(), if p["verified"] == json!(true) { "(verified)" } else { "(not verified)" })).collect::<Vec<_>>().join(", "));
        Ok(row)
    }

    /// The structure's lines in the order they are worked out, for the Components tab.
    fn list_structure_components(input: Id) -> Vec<Value> {
        require_payroll_staff()?;
        let row = db::get::<Record>("pay_structure", &input.id)?.ok_or_else(|| Error::msg("there is no such structure"))?;
        let definition = match &row["definition"] {
            Value::String(raw) => serde_json::from_str(raw).unwrap_or(Value::Null),
            other => other.clone(),
        };
        Ok(definition["components"].as_array().into_iter().flatten().enumerate().map(|(i, c)| {
            let one_line = c["formula"].as_str().unwrap_or_default().lines().filter(|l| !l.trim_start().starts_with("//")).collect::<Vec<_>>().join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
            let formula = if one_line.chars().count() > 140 { format!("{}…", one_line.chars().take(140).collect::<String>()) } else { one_line };
            let tags = c["tags"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>().join(", ");
            json!({ "id": c["id"], "position": i + 1, "code": c["id"], "label": c["label"], "kind": c["kind"], "formula": formula, "tags": tags })
        }).collect())
    }

    fn get_structure(input: Code) -> Record {
        require_payroll_staff()?;
        find_structure(&input.code, None)
    }

    fn assign_structure(input: Assign) -> Record {
        assign(input)
    }

    fn end_structure_assignment(input: EndAssignment) -> Record {
        end_assignment(input)
    }

    fn list_assignments(input: Option<ForEmployee>) -> Vec<Record> {
        require_payroll_staff()?;
        let mut find = db::find::<Record>("pay_assignment").order_by("valid_from").limit(500);
        if let Some(employee) = input.and_then(|i| i.employee) {
            find = find.filter("employee", employee.as_str());
        }
        find.all()
    }

    /// One-off figures for one person in one run (overtime, a bonus, unpaid days).
    fn set_run_input(input: RunInput) -> Record {
        set_input(input)
    }
}
