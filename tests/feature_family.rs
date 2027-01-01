//! `CFG_FTYPE.FTYPE_FAMILY`: kept by edits that do not name it, set on creation, changed and cleared later.

use serde_json::{Value, json};
use sz_configtool_lib::features::{
    AddFeatureParams, SetFeatureParams, add_feature, get_feature, set_feature,
};

const TEMPLATE: &str = include_str!("fixtures/g2config_template.json");

fn rows(config: &str) -> Vec<Value> {
    let config: Value = serde_json::from_str(config).unwrap();
    config["G2_CONFIG"]["CFG_FTYPE"].as_array().unwrap().clone()
}

fn row(config: &str, code: &str) -> Value {
    let found = rows(config).into_iter().find(|r| r["FTYPE_CODE"] == code);
    found.unwrap_or_else(|| panic!("no feature {code}"))
}

fn set_family(
    config: &str,
    feature: &str,
    family: &str,
) -> sz_configtool_lib::error::Result<String> {
    set_feature(config, SetFeatureParams::new(feature).with_family(family))
}

#[test]
fn test_family_survives_edits_that_do_not_name_it() {
    let config = set_family(TEMPLATE, "EMAIL", "GROUP_A").unwrap();
    let mut params = SetFeatureParams::new("EMAIL");
    params.version = Some(99);
    let config = set_feature(&config, params).unwrap();
    let elements = json!(["FULL_NAME"]);
    let config = add_feature(&config, AddFeatureParams::new("OTHER_FEAT", &elements)).unwrap();
    let email = row(&config, "EMAIL");
    assert_eq!(email["FTYPE_FAMILY"], "GROUP_A");
    assert_eq!(email["VERSION"], 99);
}

#[test]
fn test_set_family_changes_only_that_column() {
    let config = set_family(TEMPLATE, "EMAIL", " group_a ").unwrap();
    for (before, mut after) in rows(TEMPLATE).into_iter().zip(rows(&config)) {
        if after["FTYPE_CODE"] == "EMAIL" {
            let family = after.as_object_mut().unwrap().remove("FTYPE_FAMILY");
            assert_eq!(family, Some(json!("GROUP_A")));
        }
        assert_eq!(before, after);
    }
    assert_eq!(get_feature(&config, "EMAIL").unwrap()["family"], "GROUP_A");
}

#[test]
fn test_set_family_replaces_clears_and_reports_no_change() {
    let config = set_family(TEMPLATE, "EMAIL", "GROUP_A").unwrap();
    assert!(set_family(&config, "EMAIL", "group_a").is_err());
    let config = set_family(&config, "EMAIL", "GROUP_B").unwrap();
    assert_eq!(row(&config, "EMAIL")["FTYPE_FAMILY"], "GROUP_B");
    let config = set_family(&config, "EMAIL", " ").unwrap();
    assert_eq!(row(&config, "EMAIL")["FTYPE_FAMILY"], Value::Null);
    assert!(
        get_feature(&config, "EMAIL")
            .unwrap()
            .get("family")
            .is_none()
    );
    assert!(set_family(&config, "EMAIL", "").is_err());
}

#[test]
fn test_add_feature_with_and_without_family() {
    let elements = json!(["FULL_NAME"]);
    for (family, stored) in [
        (Some("group_a"), Some("GROUP_A")),
        (Some(" "), None),
        (None, None),
    ] {
        let mut params = AddFeatureParams::new("MY_FEAT", &elements);
        params.family = family;
        let config = add_feature(TEMPLATE, params).unwrap();
        let added = row(&config, "MY_FEAT");
        assert_eq!(added.get("FTYPE_FAMILY").and_then(Value::as_str), stored);
        assert_eq!(added.get("FTYPE_FAMILY").is_some(), stored.is_some());
    }
}

#[test]
fn test_params_read_family_from_json() {
    let add = json!({"feature": "MY_FEAT", "elementList": ["FULL_NAME"], "family": "group_a"});
    let add = AddFeatureParams::try_from(&add).unwrap();
    assert_eq!(add.family, Some("group_a"));
    let set = json!({"feature": "EMAIL", "family": ""});
    let set = SetFeatureParams::try_from(&set).unwrap();
    assert_eq!(set.family, Some(""));
}

#[test]
fn test_blank_family_clears_a_stored_value_that_is_not_a_string() {
    let mut config: Value = serde_json::from_str(TEMPLATE).unwrap();
    let ftypes = config["G2_CONFIG"]["CFG_FTYPE"].as_array_mut().unwrap();
    let email = ftypes
        .iter_mut()
        .find(|r| r["FTYPE_CODE"] == "EMAIL")
        .unwrap();
    email["FTYPE_FAMILY"] = json!(5);
    let config = set_family(&config.to_string(), "EMAIL", "").unwrap();
    assert_eq!(row(&config, "EMAIL")["FTYPE_FAMILY"], Value::Null);
}

#[test]
fn test_add_params_builder_sets_the_family() {
    let elements = json!(["FULL_NAME"]);
    let params = AddFeatureParams::new("MY_FEAT", &elements).with_family("group_a");
    let config = add_feature(TEMPLATE, params).unwrap();
    assert_eq!(row(&config, "MY_FEAT")["FTYPE_FAMILY"], "GROUP_A");
}
