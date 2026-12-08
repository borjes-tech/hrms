//! A salary structure from a form: library components, then one tax or contribution rule pack, worked out the
//! way the company picks (the pack's own `options`, such as an authority's table or the formula) on the base it
//! picks (gross pay, taxable earnings or a formula). Nothing here knows a country: the choices are the pack's.

use std::collections::BTreeMap;

use aether_sdk::prelude::*;

use crate::common::{require, require_payroll_staff, text, Record};
use crate::library::{compose, Compose};
use crate::setup::PackUse;

/// What the tax is charged on, as the form names it, and the formula that gives it.
const BASES: &[(&str, &str)] = &[("Gross pay", "total(\"earning\")"), ("Taxable earnings", "total(\"taxable\")")];
const CUSTOM: &str = "Custom formula";

#[derive(Deserialize)]
struct Form {
    code: String,
    version: String,
    name: String,
    currency: String,
    /// Ids of library components, in the order their formulas need.
    components: Vec<String>,
    /// The rule pack's record id; none builds a structure of library components only.
    #[serde(default)]
    rule: Option<String>,
    /// `option=choice`, from `list_rule_pack_choices`; none takes the pack's defaults.
    #[serde(default)]
    method: Option<String>,
    #[serde(default)]
    base: Option<String>,
    #[serde(default)]
    base_formula: Option<String>,
    #[serde(default)]
    rule_label: Option<String>,
}

#[derive(Deserialize)]
struct ForRule {
    #[serde(default)]
    rule: Option<String>,
}

fn given(value: &Option<String>) -> Option<&str> {
    value.as_deref().map(str::trim).filter(|v| !v.is_empty())
}

fn description(row: &Record) -> Value {
    match &row["description"] {
        Value::String(raw) => serde_json::from_str(raw).unwrap_or(Value::Null),
        other => other.clone(),
    }
}

/// Every choice a pack offers, one row each: `option=choice`, labelled for a person choosing.
fn choice_rows(description: &Value) -> Vec<Value> {
    let mut rows = Vec::new();
    for (name, option) in description["options"].as_object().into_iter().flatten() {
        let default = option["default"].as_str().unwrap_or_default();
        for (pick, choice) in option["choices"].as_object().into_iter().flatten() {
            let mark = if pick == default { " (default)" } else { "" };
            let label = format!("{}: {}{mark}", option["label"].as_str().unwrap_or(name), choice["label"].as_str().unwrap_or(pick));
            rows.push(json!({ "id": format!("{name}={pick}"), "name": label }));
        }
    }
    rows
}

/// The formula for what the rule is charged on.
fn base_formula(base: Option<&str>, custom: Option<&str>) -> Result<String> {
    match base.unwrap_or(BASES[0].0) {
        CUSTOM => custom.map(str::to_string).ok_or_else(|| Error::msg("write the formula the rule is charged on")),
        name => BASES.iter().find(|(n, _)| *n == name).map(|(_, f)| f.to_string()).ok_or_else(|| Error::msg(format!("there is no base `{name}`"))),
    }
}

/// Each input of the pack gets a formula: `periods_per_year` the structure's own, the one amount it reads the base.
fn arguments(inputs: &[String], base: &str) -> Result<BTreeMap<String, String>> {
    let amounts: Vec<&String> = inputs.iter().filter(|i| i.as_str() != "periods_per_year").collect();
    if amounts.len() > 1 {
        let names: Vec<&str> = amounts.iter().map(|s| s.as_str()).collect();
        return Err(Error::msg(format!("this rule reads more than one amount ({}): build the structure with compose_structure", names.join(", "))));
    }
    Ok(inputs.iter().map(|i| (i.clone(), if i == "periods_per_year" { i.clone() } else { base.to_string() })).collect())
}

fn create(form: Form) -> Result<Record> {
    let mut codes = Vec::new();
    for id in &form.components {
        let row = require("pay_component", id, "component")?;
        codes.push(text(&row, "code").unwrap_or_default().to_string());
    }
    let mut packs = Vec::new();
    if let Some(rule) = given(&form.rule) {
        let row = require("pay_rule_pack", rule, "rule pack")?;
        let described = description(&row);
        let inputs: Vec<String> = described["inputs"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        let base = base_formula(given(&form.base), given(&form.base_formula))?;
        let options = match given(&form.method) {
            Some(pick) => {
                let (name, choice) = pick.split_once('=').ok_or_else(|| Error::msg("pick how the rule is worked out from the list"))?;
                BTreeMap::from([(name.to_string(), choice.to_string())])
            }
            None => BTreeMap::new(),
        };
        let kind = text(&row, "kind").unwrap_or("rule").to_string();
        let label = given(&form.rule_label).map(str::to_string).unwrap_or_else(|| if kind == "income_tax" { "Income tax".into() } else { text(&row, "pack_id").unwrap_or_default().to_string() });
        packs.push(PackUse { pack: text(&row, "pack_id").unwrap_or_default().to_string(), id: kind, label, kind: "deduction".into(), arguments: arguments(&inputs, &base)?, tags: Vec::new(), options });
    }
    compose(Compose {
        code: form.code,
        version: form.version,
        name: form.name,
        currency: form.currency,
        components: codes,
        slabs: Vec::new(),
        negative_net: None,
        extra_inputs: Vec::new(),
        packs,
    })
}

handler! {
    /// The ways a rule pack may be worked out (its options), for the structure form's picker.
    fn list_rule_pack_choices(input: ForRule) -> Vec<Value> {
        require_payroll_staff()?;
        match given(&input.rule) {
            Some(id) => Ok(choice_rows(&description(&require("pay_rule_pack", id, "rule pack")?))),
            None => Ok(Vec::new()),
        }
    }

    /// Create a salary structure from the form: library components and one rule pack, worked out as picked.
    fn create_structure_from_form(input: Form) -> Record {
        create(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_a_row_and_the_default_is_marked() {
        let d = json!({ "options": { "method": { "label": "How", "default": "formula", "choices": {
            "formula": { "label": "Formula", "constants": {} }, "table": { "label": "Table", "constants": {} } } } } });
        let rows = choice_rows(&d);
        assert_eq!(rows, vec![json!({ "id": "method=formula", "name": "How: Formula (default)" }), json!({ "id": "method=table", "name": "How: Table" })]);
        assert!(choice_rows(&json!({})).is_empty());
    }

    #[test]
    fn the_base_is_gross_unless_another_is_picked() -> Result<()> {
        assert_eq!(base_formula(None, None)?, "total(\"earning\")");
        assert_eq!(base_formula(Some("Taxable earnings"), None)?, "total(\"taxable\")");
        assert_eq!(base_formula(Some(CUSTOM), Some("basic"))?, "basic");
        assert!(base_formula(Some(CUSTOM), None).is_err());
        assert!(base_formula(Some("Net pay"), None).is_err());
        Ok(())
    }

    #[test]
    fn the_amount_gets_the_base_and_periods_stay_the_structures() -> Result<()> {
        let got = arguments(&["taxable".into(), "periods_per_year".into()], "gross")?;
        assert_eq!(got, BTreeMap::from([("taxable".into(), "gross".into()), ("periods_per_year".into(), "periods_per_year".into())]));
        assert!(arguments(&["a".into(), "b".into()], "gross").is_err());
        Ok(())
    }
}
