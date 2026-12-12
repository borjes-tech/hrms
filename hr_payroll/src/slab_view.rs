//! Tax slab pages: one slab with its bands and what they tax, ending an edition so the next can start, and retiring.
//! The slab functions that create and list live in `library`.

use aether_sdk::dates::{format_date, parse_date};
use aether_sdk::prelude::*;

use crate::common::{require, require_admin, require_payroll_staff, text, Record};

#[derive(Deserialize)]
struct Id {
    id: String,
}

#[derive(Deserialize)]
struct End {
    id: String,
    /// The last day the edition is in force; empty keeps it open-ended.
    #[serde(default)]
    valid_to: Option<String>,
}

fn percent(rate: f64) -> String {
    format!("{}%", (rate * 100.0 * 1e6).round() / 1e6)
}

fn money(x: f64) -> String {
    format!("{x:.2}")
}

/// The bands as rows: where each starts and ends, its rate, and the yearly tax on a full band (the tax owed by
/// someone whose taxable pay reaches its top).
fn band_rows(row: &Record) -> Vec<Value> {
    let (mut lower, mut owed) = (0.0_f64, 0.0_f64);
    let mut rows = Vec::new();
    for band in row["slabs"].as_array().cloned().unwrap_or_default() {
        let upper = band[0].as_f64();
        let rate = band[1].as_f64().unwrap_or(0.0);
        if let Some(u) = upper {
            owed += (u - lower) * rate;
        }
        rows.push(json!({
            "from": money(lower),
            "to": upper.map_or_else(|| "no limit".to_string(), money),
            "rate": percent(rate),
            "tax_at_top": upper.map_or_else(String::new, |_| money(owed)),
        }));
        if let Some(u) = upper {
            lower = u;
        }
    }
    rows
}

fn detail(input: Id) -> Result<Record> {
    require_payroll_staff()?;
    let mut row = require("pay_tax_slab", &input.id, "tax slab")?;
    let bands = band_rows(&row);
    let ends = text(&row, "valid_to").map_or("it has no end date, so no later edition can start".to_string(), |d| format!("it ends on {d}"));
    row["summary"] = json!(format!(
        "{} bands. The standard deduction of {} is taken off the yearly taxable pay first. Amounts are yearly; {ends}.",
        bands.len(),
        text(&row, "standard_deduction").unwrap_or("0")
    ));
    row["can_edit"] = json!(require_admin().is_ok() && row["is_active"] != json!(false));
    Ok(row)
}

fn end(input: End) -> Result<Record> {
    require_admin()?;
    let row = require("pay_tax_slab", &input.id, "tax slab")?;
    let from = parse_date(text(&row, "valid_from").unwrap_or_default())?;
    let to = match input.valid_to.as_deref().map(str::trim).filter(|d| !d.is_empty()) {
        Some(day) => {
            let to = parse_date(day)?;
            if to < from {
                return Err(Error::msg("the edition ends on or after the day it starts"));
            }
            Some(format_date(to))
        }
        None => None,
    };
    db::update("pay_tax_slab", &input.id, &json!({ "valid_to": to }))?.ok_or_else(|| Error::msg("there is no such slab"))
}

handler! {
    /// One tax slab for its page, with a sentence about what it holds.
    fn get_tax_slab(input: Id) -> Record {
        detail(input)
    }

    /// The bands of a slab, with the yearly tax at the top of each.
    fn list_tax_slab_bands(input: Id) -> Vec<Value> {
        require_payroll_staff()?;
        Ok(band_rows(&require("pay_tax_slab", &input.id, "tax slab")?))
    }

    /// Set or clear the last day of an edition, so the next year's edition can start after it.
    fn update_tax_slab(input: End) -> Record {
        end(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bands_show_their_limits_rate_and_the_tax_at_each_top() {
        let row = json!({ "slabs": [[36000, 0.0], [46000, 0.05], [null, 0.25]] });
        let rows = band_rows(&row);
        assert_eq!(rows[0], json!({ "from": "0.00", "to": "36000.00", "rate": "0%", "tax_at_top": "0.00" }));
        assert_eq!(rows[1], json!({ "from": "36000.00", "to": "46000.00", "rate": "5%", "tax_at_top": "500.00" }));
        assert_eq!(rows[2], json!({ "from": "46000.00", "to": "no limit", "rate": "25%", "tax_at_top": "" }));
    }
}
