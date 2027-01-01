//! Relationship classes (CFG_RCLASS) and relationship types (CFG_RTYPE)
//!
//! Read-only access to the stored rows. A relationship type belongs to a
//! relationship class through `RCLASS_ID`.

use crate::error::{Result, SzConfigError};
use serde_json::Value;

/// One code table: a section whose rows carry an integer id and a code.
struct CodeTable {
    section: &'static str,
    id_field: &'static str,
    code_field: &'static str,
    label: &'static str,
}

const RELATIONSHIP_CLASSES: CodeTable = CodeTable {
    section: "CFG_RCLASS",
    id_field: "RCLASS_ID",
    code_field: "RCLASS_CODE",
    label: "Relationship class",
};

const RELATIONSHIP_TYPES: CodeTable = CodeTable {
    section: "CFG_RTYPE",
    id_field: "RTYPE_ID",
    code_field: "RTYPE_CODE",
    label: "Relationship type",
};

impl CodeTable {
    fn rows(&self, config_json: &str) -> Result<Vec<Value>> {
        let config: Value = serde_json::from_str(config_json)
            .map_err(|e| SzConfigError::JsonParse(e.to_string()))?;
        config["G2_CONFIG"][self.section]
            .as_array()
            .cloned()
            .ok_or_else(|| SzConfigError::MissingSection(self.section.to_string()))
    }

    fn list(&self, config_json: &str) -> Result<Vec<Value>> {
        let mut rows = self.rows(config_json)?;
        rows.sort_by_key(|row| row[self.id_field].as_i64().unwrap_or(0));
        Ok(rows)
    }

    fn get(&self, config_json: &str, id_or_code: &str) -> Result<Value> {
        let code = id_or_code.trim().to_uppercase();
        let id = code.parse::<i64>().ok();
        self.rows(config_json)?
            .into_iter()
            .find(|row| match id {
                Some(id) => row[self.id_field].as_i64() == Some(id),
                None => row[self.code_field].as_str() == Some(code.as_str()),
            })
            .ok_or_else(|| SzConfigError::NotFound(format!("{}: {code}", self.label)))
    }
}

/// List all relationship classes (stored CFG_RCLASS rows), sorted by `RCLASS_ID`
///
/// # Errors
/// - `JsonParse` if `config_json` is invalid
/// - `MissingSection` if CFG_RCLASS doesn't exist
///
/// # Example
/// ```
/// use sz_configtool_lib::relationships::list_relationship_classes;
/// let config = r#"{"G2_CONFIG": {"CFG_RCLASS": [{"RCLASS_ID": 2, "RCLASS_CODE": "DISCLOSED"}]}}"#;
/// assert_eq!(list_relationship_classes(config).unwrap()[0]["RCLASS_CODE"], "DISCLOSED");
/// ```
pub fn list_relationship_classes(config_json: &str) -> Result<Vec<Value>> {
    RELATIONSHIP_CLASSES.list(config_json)
}

/// Get one relationship class (stored CFG_RCLASS row) by ID or code
///
/// # Arguments
/// * `config_json` - JSON configuration string
/// * `relationship_class` - `RCLASS_ID` (integer string) or `RCLASS_CODE` (case-insensitive)
///
/// # Errors
/// - `JsonParse` if `config_json` is invalid
/// - `MissingSection` if CFG_RCLASS doesn't exist
/// - `NotFound` if no row matches
pub fn get_relationship_class(config_json: &str, relationship_class: &str) -> Result<Value> {
    RELATIONSHIP_CLASSES.get(config_json, relationship_class)
}

/// List all relationship types (stored CFG_RTYPE rows), sorted by `RTYPE_ID`
///
/// # Errors
/// - `JsonParse` if `config_json` is invalid
/// - `MissingSection` if CFG_RTYPE doesn't exist
///
/// # Example
/// ```
/// use sz_configtool_lib::relationships::list_relationship_types;
/// let config = r#"{"G2_CONFIG": {"CFG_RTYPE": [{"RTYPE_ID": 11, "RTYPE_CODE": "DISCLOSED"}]}}"#;
/// assert_eq!(list_relationship_types(config).unwrap()[0]["RTYPE_ID"], 11);
/// ```
pub fn list_relationship_types(config_json: &str) -> Result<Vec<Value>> {
    RELATIONSHIP_TYPES.list(config_json)
}

/// Get one relationship type (stored CFG_RTYPE row) by ID or code
///
/// # Arguments
/// * `config_json` - JSON configuration string
/// * `relationship_type` - `RTYPE_ID` (integer string) or `RTYPE_CODE` (case-insensitive)
///
/// # Errors
/// - `JsonParse` if `config_json` is invalid
/// - `MissingSection` if CFG_RTYPE doesn't exist
/// - `NotFound` if no row matches
pub fn get_relationship_type(config_json: &str, relationship_type: &str) -> Result<Value> {
    RELATIONSHIP_TYPES.get(config_json, relationship_type)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = r#"{"G2_CONFIG": {
        "CFG_RCLASS": [
            {"RCLASS_ID": 2, "RCLASS_CODE": "DISCLOSED", "RCLASS_DESC": "Disclosed", "IS_DISCLOSED": "Yes"},
            {"RCLASS_ID": 1, "RCLASS_CODE": "DERIVED", "RCLASS_DESC": "Derived", "IS_DISCLOSED": "No"}],
        "CFG_RTYPE": [
            {"RTYPE_ID": 11, "RTYPE_CODE": "DISCLOSED", "RTYPE_DESC": "Disclosed", "RCLASS_ID": 2, "BREAK_RES": "No"},
            {"RTYPE_ID": 1, "RTYPE_CODE": "RESOLVED", "RTYPE_DESC": "Resolved", "RCLASS_ID": 1, "BREAK_RES": "No"}]}}"#;

    #[test]
    fn lists_are_sorted_by_id_and_keep_every_stored_column() {
        let classes = list_relationship_classes(CONFIG).unwrap();
        assert_eq!(classes[0]["RCLASS_ID"], 1);
        assert_eq!(classes[1]["IS_DISCLOSED"], "Yes");
        let types = list_relationship_types(CONFIG).unwrap();
        assert_eq!(types[0]["RTYPE_ID"], 1);
        assert_eq!(types[1].as_object().unwrap().len(), 5);
    }

    #[test]
    fn get_accepts_id_or_any_case_code() {
        for key in ["2", " 2 ", "disclosed"] {
            let class = get_relationship_class(CONFIG, key).unwrap();
            assert_eq!(class["RCLASS_ID"], 2, "{key}");
        }
        for key in ["11", "Disclosed"] {
            let rtype = get_relationship_type(CONFIG, key).unwrap();
            assert_eq!(rtype["RTYPE_ID"], 11, "{key}");
        }
    }

    #[test]
    fn errors_name_the_cause() {
        for key in ["99", "NOPE"] {
            let err = get_relationship_type(CONFIG, key).unwrap_err();
            assert!(matches!(err, SzConfigError::NotFound(_)), "{key}: {err}");
        }
        let empty = r#"{"G2_CONFIG": {}}"#;
        let err = list_relationship_classes(empty).unwrap_err();
        assert!(matches!(err, SzConfigError::MissingSection(_)), "{err}");
        let err = list_relationship_types("not json").unwrap_err();
        assert!(matches!(err, SzConfigError::JsonParse(_)), "{err}");
    }
}
