//! Small helpers every part of the plugin uses.

use aether_sdk::prelude::*;

pub use aether_sdk::records::{id_of, is_off, pick, require, text, today, Record};

pub use aether_sdk::records::next_number;

/// A write that fails with a plain message for the caller when the kernel refuses it. Messages written for
/// people (a rule's refusal, a value the model refused, a guarded write that changed) pass through; database
/// and kernel internals go to the log, and the person sees only `what`.
pub fn explain<T>(result: Result<T>, what: &str) -> Result<T> {
    result.map_err(|error| match error {
        Error::Message(message) => Error::Message(message),
        Error::InvalidRequest(message) if message.starts_with("aether: ") => {
            Error::msg(format!("{what}: {}", message.trim_start_matches("aether: ")))
        }
        other => {
            aether_sdk::log::error(format!("{what}: {other}"));
            Error::msg(what)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explain_hides_database_internals() {
        let raw: Result<()> = Err(Error::Database("Database index `idx_x` already contains 'E1', with record `employee:abc`".into()));
        assert_eq!(explain(raw, "could not create this employee").unwrap_err().to_string(), "could not create this employee");
        let plain: Result<()> = Err(Error::msg("only HR staff can do that"));
        assert_eq!(explain(plain, "x").unwrap_err().to_string(), "only HR staff can do that");
    }
}

/// Organisation-wide figures are for HR staff.
pub fn require_hr_staff() -> Result<()> {
    let me = context::current()?;
    if me.has_role("hr.hr_user") || me.has_role("hr.hr_manager") {
        Ok(())
    } else {
        Err(Error::msg("only HR staff can see the HR overview"))
    }
}

/// Pay is for HR managers: the wage, its currency and frequency, and how pay is decided.
pub fn require_pay_manager() -> Result<()> {
    if context::current()?.has_role("hr.hr_manager") {
        Ok(())
    } else {
        Err(Error::msg("only an HR manager can change pay"))
    }
}

/// A code made from a name, abbreviated and lower case: initials of the words ("Quality Assurance" → `qa`),
/// or the first three letters of a single word ("Finance" → `fin`). Codes are made, not typed.
pub fn code_from(name: &str) -> String {
    let words: Vec<&str> = name.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let code: String = match words.as_slice() {
        [] => String::new(),
        [one] => one.chars().take(3).collect(),
        many => many.iter().filter_map(|w| w.chars().next()).take(6).collect(),
    };
    if code.is_empty() { "item".to_string() } else { code.to_ascii_lowercase() }
}

/// The code for a new `model` row: the one given (imports, demo data, rule packs), else one made from
/// `name`, with `2`, `3`… added while that is taken.
pub fn new_code(model: &str, given: Option<&str>, name: &str) -> Result<String> {
    code_for(model, given, name, None)
}

/// The code for an existing row `own` whose name changed: made from the new name, never clashing with other rows.
pub fn renewed_code(model: &str, own: &str, name: &str) -> Result<String> {
    code_for(model, None, name, Some(own))
}

fn code_for(model: &str, given: Option<&str>, name: &str, own: Option<&str>) -> Result<String> {
    if let Some(code) = given.map(str::trim).filter(|c| !c.is_empty()) {
        return Ok(code.to_string());
    }
    let base = code_from(name);
    let mut code = base.clone();
    let mut n = 1;
    loop {
        let taken = db::find::<Record>(model).filter("code", code.as_str()).first()?;
        let mine = taken.as_ref().zip(own).is_some_and(|(row, own)| text(row, "id").is_some_and(|id| id.rsplit(':').next() == own.rsplit(':').next()));
        if taken.is_none() || mine {
            return Ok(code);
        }
        n += 1;
        code = format!("{base}{n}");
    }
}

/// On a change that renames a row, give it the code its new name makes (unless the change sets a code itself).
pub fn follow_name(model: &str, id: &str, data: &mut Record) -> Result<()> {
    if text(data, "code").is_none() {
        if let Some(name) = text(data, "name").map(str::to_string) {
            data["code"] = json!(renewed_code(model, id, &name)?);
        }
    }
    Ok(())
}

#[cfg(test)]
mod code_tests {
    use super::code_from;

    #[test]
    fn codes_are_made_from_names() {
        assert_eq!(code_from("Human Resources"), "hr");
        assert_eq!(code_from("Quality Assurance"), "qa");
        assert_eq!(code_from("Finance"), "fin");
        assert_eq!(code_from("  R&D -- Lab 2 "), "rdl2");
        assert_eq!(code_from("€€€"), "item");
    }
}

/// One row of a file imported into a model, as the kernel's importer sends it to the model's
/// `import` function (see the model file's `import` and the kernel's import documentation).
#[derive(Deserialize)]
pub struct ImportRow {
    /// The row's values by field name; links are already record ids.
    pub data: Record,
    /// The record the row matched by the import's key, when it updates.
    #[serde(default)]
    pub existing: Option<Record>,
    /// Check the row and keep nothing: the kernel takes every write back.
    #[serde(default)]
    pub dry_run: bool,
}

/// The record an import created, to take back when the import is undone.
#[derive(Deserialize)]
pub struct ImportUndo {
    pub id: String,
}

impl ImportRow {
    /// A new record goes through `create`, the same as the New form; a matched one through
    /// `change`, the same as the edit form, which takes `{ id, ...fields }`.
    pub fn create_or_change<C: serde::de::DeserializeOwned>(
        self,
        create: impl FnOnce(Record) -> Result<Record>,
        change: impl FnOnce(C) -> Result<Record>,
    ) -> Result<Record> {
        let Some(existing) = &self.existing else {
            return create(self.data);
        };
        let mut input = self.data;
        input["id"] = json!(id_of(existing)?);
        change(form(input)?)
    }
}

/// A form's input read from a record, with the form's own words when a field does not fit.
pub fn form<T: serde::de::DeserializeOwned>(input: Record) -> Result<T> {
    serde_json::from_value(input).map_err(|error| Error::msg(format!("the row does not fit: {error}")))
}
