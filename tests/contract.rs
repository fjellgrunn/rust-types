use fjell_types::*;
use serde_json::{Value, json};

fn rows() -> Vec<Item> {
    loads(include_str!("../fixtures/items.json")).unwrap()
}
#[test]
fn key_corpus() -> Result<()> {
    let corpus: Value = serde_json::from_str(include_str!("../fixtures/keys.json")).unwrap();
    for case in corpus["valid"].as_array().unwrap() {
        let k = Key::from_value(&case["key"])?;
        assert_eq!(k.token(), case["token"]);
        assert_eq!(json!(k), case["key"]);
        if let Some(parent) = k.parent() {
            assert_eq!(parent.child(k.kt(), k.pk().clone())?, k);
        }
    }
    for case in corpus["invalid"].as_array().unwrap() {
        assert!(Key::from_value(case).is_err(), "{case}");
    }
    let mut key = Key::new("a", 0)?;
    for _ in 0..5 {
        key = key.child("b", 0)?;
    }
    assert!(key.child("c", 1).is_err());
    assert_ne!(Key::new("a", 0)?, Key::new("a", "0")?);
    Ok(())
}

#[test]
fn document_contract() -> Result<()> {
    let items = rows();
    assert_eq!(loads(&dumps(&items)?)?, items);
    let row = &items[2];
    assert_eq!(row.reference("merchant")?.as_ref(), Some(items[4].key()));
    assert_eq!(row.reference("missing")?, None);
    for data in ["{}", "[1]", "null", "[", "[{}]"] {
        assert!(loads(data).is_err());
    }
    assert!(dumps(&[row.clone(), row.clone()]).is_err());
    assert!(loads(&format!("[{},{}]", row.to_json(), row.to_json())).is_err());
    assert!(Item::from_json(&row.to_json().replacen("\"pk\":0", "\"pk\":3,\"pk\":0", 1)).is_err());
    for at in [
        Value::Null,
        json!("2026-02-30T04:00:00.000Z"),
        json!("2026-11-01T24:00:00.000Z"),
        json!("2026-11-01T00:00:60.000Z"),
    ] {
        let mut data = row.data().clone();
        data["events"]["created"]["at"] = at;
        assert!(Item::new(data).is_err());
    }
    assert!(row.with_field("key", json!({})).is_err());
    assert!(row.with_field("refs", json!({"shop":{}})).is_err());
    assert!(row.with_field("aggs", json!({"shops":[{}]})).is_err());
    assert!(row.with_field("cost", json!(9007199254740992u64)).is_err());
    assert_eq!(
        row.with_field("aggs", json!({"shops":[{"key":items[4].key()}]}))?
            .key(),
        row.key()
    );
    Ok(())
}

#[test]
fn numeric_snapshot_equality_is_recursive_and_type_safe() -> Result<()> {
    let entry = &rows()[2];
    let a = entry.with_field("extra", json!([{"value": 1, "zero": -0.0}]))?;
    let b = entry.with_field("extra", json!([{"zero": 0, "value": 1.0}]))?;
    assert_eq!(a, b);
    assert!(b.data()["extra"][0]["value"].is_f64());
    for changed in [
        json!(true),
        json!("1"),
        json!(1.0000000000000002),
        Value::Null,
    ] {
        assert_ne!(
            a,
            entry.with_field("extra", json!([{"zero": 0, "value": changed}]))?
        );
    }
    assert_ne!(a, entry.with_field("extra", json!([{"value": 1}]))?);
    assert_ne!(
        entry.with_field("extra", json!([1, 2]))?,
        entry.with_field("extra", json!([2, 1]))?
    );
    Ok(())
}

#[test]
fn managed_event_profile_uses_real_calendar_dates_and_exact_milliseconds() {
    let mut data = rows()[0].data().clone();
    for stamp in [
        "0001-01-01T00:00:00.000Z",
        "2000-02-29T12:00:00.090Z",
        "2024-02-29T23:59:59.999Z",
        "9999-12-31T23:59:59.999Z",
    ] {
        data["events"]["updated"]["at"] = json!(stamp);
        let actual = Item::new(data.clone()).unwrap();
        assert_eq!(actual.data()["events"]["updated"]["at"], stamp);
    }
    for stamp in [
        "0000-01-01T00:00:00.000Z",
        "1900-02-29T12:00:00.000Z",
        "2100-02-29T12:00:00.000Z",
        "2026-04-31T12:00:00.000Z",
        "2026-04-30T12:00:00.00Z",
        "2026-04-30T12:00:00.0000Z",
        "2026-04-30T12:00:00.000z",
        "2026-04-30t12:00:00.000Z",
        "2026-04-30T12:00:00.000+00:00",
        "2026-04-30T12:60:00.000Z",
        "2026-04-30T24:00:00.000Z",
        "2026-04-30T12:00:60.000Z",
        "2026-04-30T12:00:00.00é",
        "",
    ] {
        data["events"]["updated"]["at"] = json!(stamp);
        assert!(Item::new(data.clone()).is_err(), "{stamp}");
    }
    assert_eq!(Error::Http(403).to_string(), "HTTP request failed (403)");
}
