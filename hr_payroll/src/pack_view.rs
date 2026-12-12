//! A read-only look at the tax and contribution rules: each pack's explanation (its `source`), the online
//! pages and saved documents it was checked against, its tables and its own tests. The saved documents are
//! described by `sources/MANIFEST.json` of the shipped archive; an imported pack shows only the names it lists.

use aether_sdk::prelude::*;

use crate::common::{require, require_payroll_staff, text, Record};

#[derive(Deserialize)]
struct Id {
    id: String,
}

fn description(row: &Record) -> Value {
    match &row["description"] {
        Value::String(raw) => serde_json::from_str(raw).unwrap_or(Value::Null),
        other => other.clone(),
    }
}

fn pack(id: &str) -> Result<(Record, Value)> {
    require_payroll_staff()?;
    let row = require("pay_rule_pack", id, "rule pack")?;
    // The same packs the lists show: a pack of another company's country is not opened by its address either.
    if crate::setup::working_country()?.as_deref() != text(&row, "country").map(str::to_lowercase).as_deref() {
        return Err(Error::msg("this rule pack is not for the country of the company you work in"));
    }
    let described = description(&row);
    Ok((row, described))
}

/// The web addresses written in a text, in order, without trailing punctuation.
fn urls_in(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for word in text.split(|c: char| c.is_whitespace() || c == '(' || c == ')') {
        if word.starts_with("https://") || word.starts_with("http://") {
            let url = word.trim_end_matches(['.', ',', ';', ':']).to_string();
            if !found.contains(&url) {
                found.push(url);
            }
        }
    }
    found
}

fn kind_label(kind: &str) -> String {
    let spaced = kind.replace('_', " ");
    let mut chars = spaced.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// A constant shown as text: a number as written, a table as a count of rows (they have their own list).
fn constant_text(value: &Value) -> String {
    match value {
        Value::Array(rows) => format!("a table of {} rows (see Bands)", rows.len()),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn manifest() -> Result<Vec<Value>> {
    let files = crate::seed::unzip_stored(crate::seed::BUNDLE)?;
    let Some(raw) = files.get("sources/MANIFEST.json") else { return Ok(Vec::new()) };
    let parsed: Value = serde_json::from_str(raw).map_err(|e| Error::msg(format!("the sources manifest: {e}")))?;
    Ok(parsed["files"].as_array().cloned().unwrap_or_default())
}

fn list() -> Result<Vec<Value>> {
    require_payroll_staff()?;
    // Only the packs of the country of the company the person works in; none while it has no country.
    let rows: Vec<Record> = match crate::setup::working_country()? {
        Some(code) => db::find("pay_rule_pack").filter("country", code.as_str()).order_by("pack_id").limit(200).all()?,
        None => Vec::new(),
    };
    Ok(rows
        .iter()
        .map(|row| {
            let described = description(row);
            let source = described["source"].as_str().unwrap_or_default();
            let documents = described["source_files"].as_array().map_or(0, Vec::len);
            json!({
                "id": row["id"], "pack_id": row["pack_id"], "country": row["country"].as_str().unwrap_or_default().to_uppercase(),
                "kind": kind_label(text(row, "kind").unwrap_or_default()), "currency": row["currency"], "valid_from": row["valid_from"],
                "valid_to": row["valid_to"], "verified": row["verified"], "is_active": row["is_active"],
                "sources": format!("{} online, {} saved", urls_in(source).len(), documents),
            })
        })
        .collect())
}

fn detail(input: Id) -> Result<Value> {
    let (row, described) = pack(&input.id)?;
    let source = described["source"].as_str().unwrap_or("No explanation was written for this pack.");
    let inputs: Vec<&str> = described["inputs"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
    let mut explanation = format!("{source}\n\n**Reads:** {}", if inputs.is_empty() { "nothing".to_string() } else { inputs.join(", ") });
    if let Some(constants) = described["constants"].as_object().filter(|c| !c.is_empty()) {
        explanation.push_str("\n\n**Figures:**\n");
        for (name, value) in constants {
            explanation.push_str(&format!("\n- {name}: {}", constant_text(value)));
        }
    }
    for (name, option) in described["options"].as_object().into_iter().flatten() {
        let default = option["default"].as_str().unwrap_or_default();
        explanation.push_str(&format!("\n\n**Choice `{name}`:** {} (a structure picks one)\n", option["label"].as_str().unwrap_or_default()));
        for (pick, choice) in option["choices"].as_object().into_iter().flatten() {
            let sets: Vec<String> = choice["constants"].as_object().into_iter().flatten().map(|(k, v)| format!("{k} = {v}")).collect();
            let source = choice["source_ref"].as_str().map(|s| format!("; source: {s}")).unwrap_or_default();
            let mark = if pick == default { " (default)" } else { "" };
            explanation.push_str(&format!("\n- `{pick}`{mark}: {} ({}{source})", choice["label"].as_str().unwrap_or_default(), sets.join(", ")));
        }
    }
    if row["verified"] != json!(true) {
        explanation.push_str("\n\n**Not verified:** nobody has checked every figure against the source yet. A pay run that uses it cannot be approved.");
    }
    Ok(json!({
        "id": row["id"], "pack_id": row["pack_id"], "country": row["country"].as_str().unwrap_or_default().to_uppercase(),
        "kind": kind_label(text(&row, "kind").unwrap_or_default()), "currency": row["currency"], "valid_from": row["valid_from"],
        "valid_to": row["valid_to"], "verified": row["verified"], "is_active": row["is_active"], "tests": row["tests"],
        "explanation": explanation,
    }))
}

/// The online pages the explanation cites, then the saved documents with where and when they were read.
fn sources(input: Id) -> Result<Vec<Value>> {
    let (_, described) = pack(&input.id)?;
    let manifest = manifest()?;
    let mut rows = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for path in described["source_files"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        let entry = manifest.iter().find(|f| f["path"].as_str() == Some(path));
        let url = entry.and_then(|f| f["url"].as_str()).unwrap_or_default();
        seen.push(url.to_string());
        rows.push(json!({
            "id": path, "type": "Saved document", "document": path, "describes": entry.map_or(Value::Null, |f| f["describes"].clone()),
            "kind": entry.map_or(Value::Null, |f| f["kind"].clone()), "url": url, "retrieved": entry.map_or(Value::Null, |f| f["retrieved"].clone()),
            "sha256": entry.map_or(Value::Null, |f| f["sha256"].clone()),
        }));
    }
    for url in urls_in(described["source"].as_str().unwrap_or_default()) {
        if !seen.contains(&url) {
            rows.push(json!({ "id": url, "type": "Online page", "url": url }));
        }
    }
    Ok(rows)
}

/// Every table constant (`[[upper, rate], ...]`) as rows: from, up to, rate.
fn bands(input: Id) -> Result<Vec<Value>> {
    let (_, described) = pack(&input.id)?;
    let mut rows = Vec::new();
    for (name, value) in described["constants"].as_object().into_iter().flatten() {
        let Some(table) = value.as_array() else { continue };
        let mut from = Value::from(0);
        for (i, band) in table.iter().enumerate() {
            let (upper, rate) = (&band[0], &band[1]);
            rows.push(json!({
                "id": format!("{name}-{i}"), "table": name, "from": from, "to": if upper.is_null() { json!("and above") } else { upper.clone() },
                "rate": rate.as_f64().map_or_else(|| rate.to_string(), |r| format!("{}%", (r * 1000.0).round() / 10.0)),
            }));
            from = upper.clone();
        }
    }
    Ok(rows)
}

/// The pack's own tests: what goes in, what must come out, and where that figure comes from.
fn tests(input: Id) -> Result<Vec<Value>> {
    let (_, described) = pack(&input.id)?;
    Ok(described["tests"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
        .map(|(i, t)| {
            let options = t["options"].as_object().into_iter().flatten().map(|(k, v)| format!("{k}: {}", v.as_str().unwrap_or_default()));
            let inputs: Vec<String> = options.chain(t["inputs"].as_object().into_iter().flatten().map(|(k, v)| format!("{k} = {v}"))).collect();
            json!({ "id": i, "name": t["name"], "inputs": inputs.join(", "), "expect": t["expect"], "origin": t["origin"].as_str().unwrap_or("not stated") })
        })
        .collect())
}

handler! {
    /// Every rule pack, read-only, with how many sources back it.
    fn list_tax_rules(_: Empty) -> Vec<Value> {
        list()
    }

    /// One rule pack: its explanation, figures and whether it was verified.
    fn get_tax_rule(input: Id) -> Value {
        detail(input)
    }

    fn list_tax_rule_sources(input: Id) -> Vec<Value> {
        sources(input)
    }

    fn list_tax_rule_bands(input: Id) -> Vec<Value> {
        bands(input)
    }

    fn list_tax_rule_tests(input: Id) -> Vec<Value> {
        tests(input)
    }
}

#[cfg(test)]
mod check {
    use super::*;

    #[test]
    fn urls_are_found_once_and_without_trailing_punctuation() {
        let text = "KRA PAYE (https://www.kra.go.ke/paye), read 2026; see https://a.example/x. Again https://a.example/x";
        assert_eq!(urls_in(text), vec!["https://www.kra.go.ke/paye", "https://a.example/x"]);
    }

    #[test]
    fn every_saved_document_of_a_shipped_pack_is_in_the_manifest() -> Result<()> {
        let files = crate::seed::unzip_stored(crate::seed::BUNDLE)?;
        let listed: Vec<String> = manifest()?.iter().filter_map(|f| f["path"].as_str().map(str::to_string)).collect();
        assert!(!listed.is_empty(), "the archive has no sources manifest");
        for (name, body) in files.iter().filter(|(n, _)| n.ends_with(".json") && !n.starts_with("sources/")) {
            let described: Value = serde_json::from_str(body).map_err(|e| Error::msg(e.to_string()))?;
            for path in described["source_files"].as_array().into_iter().flatten().filter_map(Value::as_str) {
                assert!(listed.iter().any(|l| l == path), "{name}: {path} is not in the manifest");
            }
        }
        Ok(())
    }
}
