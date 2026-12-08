//! A rule pack may offer ways of working it out (`options`): an authority's printed table or the exact formula,
//! say. Each choice replaces some of the pack's constants, so nothing here knows any country. A structure picks a
//! choice per option; an option it does not pick takes the pack's default. The engine never sees `options`: it gets
//! the pack with the chosen constants already in place.
// shortcut: lives here because hr_payroll is pinned to an engine without options; move it into the engine when migrating.

use std::collections::BTreeMap;

use aether_sdk::prelude::*;
use sp_engine::RulePack;

/// The description with the chosen constants in place, and every option's choice (defaults included).
pub(crate) fn choose(description: &Value, wanted: &BTreeMap<String, String>) -> Result<(Value, BTreeMap<String, String>)> {
    let id = description["id"].as_str().unwrap_or("the pack");
    let options = description["options"].as_object().cloned().unwrap_or_default();
    if let Some(unknown) = wanted.keys().find(|name| !options.contains_key(*name)) {
        return Err(Error::msg(format!("{id} has no option `{unknown}`")));
    }
    let mut out = description.clone();
    let mut chosen = BTreeMap::new();
    for (name, option) in &options {
        let pick = match wanted.get(name) {
            Some(pick) => pick.as_str(),
            None => option["default"].as_str().ok_or_else(|| Error::msg(format!("{id}: the option `{name}` has no default")))?,
        };
        let choice = option["choices"].get(pick).ok_or_else(|| {
            let names: Vec<&str> = option["choices"].as_object().into_iter().flatten().map(|(k, _)| k.as_str()).collect();
            Error::msg(format!("{id}: the option `{name}` has no choice `{pick}` (it has {})", names.join(", ")))
        })?;
        for (constant, value) in choice["constants"].as_object().into_iter().flatten() {
            let slot = out["constants"].get_mut(constant).ok_or_else(|| Error::msg(format!("{id}: `{name}` = `{pick}` sets `{constant}`, which is not a constant of the pack")))?;
            *slot = value.clone();
        }
        chosen.insert(name.clone(), pick.to_string());
    }
    Ok((out, chosen))
}

/// Every choice is valid, then each test is run with the choices it names.
pub(crate) fn run_tests(description: &Value, expression: &str) -> Result<Vec<(String, std::result::Result<(), String>)>> {
    for (name, option) in description["options"].as_object().into_iter().flatten() {
        for pick in option["choices"].as_object().into_iter().flatten().map(|(k, _)| k) {
            choose(description, &BTreeMap::from([(name.clone(), pick.clone())]))?;
        }
    }
    let mut results = Vec::new();
    for test in description["tests"].as_array().into_iter().flatten() {
        let wanted: BTreeMap<String, String> = serde_json::from_value(test.get("options").cloned().unwrap_or(json!({})))
            .map_err(|e| Error::msg(format!("a test's options: {e}")))?;
        let (mut one, _) = choose(description, &wanted)?;
        one["tests"] = json!([test]);
        results.extend(RulePack::parse(&one.to_string(), expression).map_err(Error::msg)?.run_tests());
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pack() -> Value {
        json!({
            "id": "xx.tax.1", "constants": { "step": 0, "rate": 0.1 },
            "options": { "method": { "label": "How", "default": "exact", "choices": {
                "exact": { "label": "Exact", "constants": { "step": 0 } },
                "rows": { "label": "Rows", "constants": { "step": 5 } } } } },
        })
    }

    #[test]
    fn a_choice_replaces_its_constants_and_the_default_applies_otherwise() -> Result<()> {
        let (out, chosen) = choose(&pack(), &BTreeMap::new())?;
        assert_eq!((out["constants"]["step"].clone(), chosen["method"].as_str()), (json!(0), "exact"));
        let (out, _) = choose(&pack(), &BTreeMap::from([("method".into(), "rows".into())]))?;
        assert_eq!(out["constants"], json!({ "step": 5, "rate": 0.1 }));
        Ok(())
    }

    #[test]
    fn an_unknown_option_choice_or_constant_is_refused() {
        assert!(choose(&pack(), &BTreeMap::from([("nope".into(), "rows".into())])).is_err());
        assert!(choose(&pack(), &BTreeMap::from([("method".into(), "nope".into())])).is_err());
        let mut bad = pack();
        bad["options"]["method"]["choices"]["rows"]["constants"] = json!({ "missing": 1 });
        assert!(choose(&bad, &BTreeMap::from([("method".into(), "rows".into())])).is_err());
    }

    #[test]
    fn a_pack_without_options_is_unchanged() -> Result<()> {
        let plain = json!({ "id": "xx.tax.1", "constants": { "rate": 0.1 } });
        assert_eq!(choose(&plain, &BTreeMap::new())?.0, plain);
        Ok(())
    }
}
