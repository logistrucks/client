//! Contract tests over the shared fixtures.
//!
//! The platform's PHP test suite reads the very same files: a fixture accepted
//! here and rejected there (or the other way round) is a protocol bug.
#![allow(
    clippy::expect_used,
    reason = "a broken fixture must fail the test loudly"
)]

use std::fs;
use std::path::{Path, PathBuf};

use jsonschema::Validator;
use logistrucks_protocol::{
    BATCH_SCHEMA_V1, Batch, Event, EventData, PROTOCOL_VERSION, SessionEnded, SessionStarted,
};
use serde_json::Value;
use uuid::Uuid;

/// Event types the Rust crate can produce; unknown types only go through the
/// schema.
const KNOWN_TYPES: &[&str] = &["session.started", "session.ended"];

fn validator() -> Validator {
    let schema: Value = serde_json::from_str(BATCH_SCHEMA_V1).expect("schema is valid JSON");
    jsonschema::draft202012::new(&schema).expect("schema is a valid JSON Schema")
}

fn fixtures(kind: &str) -> Vec<(PathBuf, Value)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/v1")
        .join(kind);
    let mut paths: Vec<PathBuf> = fs::read_dir(&dir)
        .expect("fixture folder exists")
        .map(|entry| entry.expect("readable entry").path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "no fixture in {}", dir.display());

    paths
        .into_iter()
        .map(|path| {
            let text = fs::read_to_string(&path).expect("readable fixture");
            let value = serde_json::from_str(&text).expect("fixture is valid JSON");
            (path, value)
        })
        .collect()
}

fn only_known_types(batch: &Value) -> bool {
    batch["events"]
        .as_array()
        .expect("events is an array")
        .iter()
        .all(|event| KNOWN_TYPES.contains(&event["type"].as_str().unwrap_or_default()))
}

#[test]
fn valid_fixtures_match_the_schema() {
    let validator = validator();
    for (path, batch) in fixtures("valid") {
        let errors: Vec<String> = validator
            .iter_errors(&batch)
            .map(|error| format!("{} at {}", error, error.instance_path()))
            .collect();
        assert!(errors.is_empty(), "{}: {errors:#?}", path.display());
    }
}

#[test]
fn invalid_fixtures_are_rejected_by_the_schema() {
    let validator = validator();
    for (path, batch) in fixtures("invalid") {
        assert!(
            !validator.is_valid(&batch),
            "{} should be rejected",
            path.display()
        );
    }
}

#[test]
fn known_fixtures_round_trip_through_rust_types() {
    let mut checked = 0;
    for (path, original) in fixtures("valid") {
        if !only_known_types(&original) {
            continue;
        }
        let batch: Batch = serde_json::from_value(original.clone())
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        let back = serde_json::to_value(&batch).expect("serializable batch");
        assert_eq!(back, original, "{} changed in a round trip", path.display());
        checked += 1;
    }
    assert!(checked > 0, "no fixture exercises the Rust types");
}

#[test]
fn every_rust_event_type_matches_the_schema() {
    let session = Uuid::now_v7();
    let events: Vec<Event> = every_event_type()
        .into_iter()
        .enumerate()
        .map(|(seq, data)| Event::now(seq as u64, session, Some(81_234), data))
        .collect();
    let batch = Batch {
        protocol_version: PROTOCOL_VERSION,
        plugin_version: env!("CARGO_PKG_VERSION").to_owned(),
        game_id: "eut2".to_owned(),
        game_version: "1.18".to_owned(),
        sdk_version: "1.1".to_owned(),
        sent_at: 1_794_744_000_000,
        events,
    };

    let json = serde_json::to_value(&batch).expect("serializable batch");
    let errors: Vec<String> = validator()
        .iter_errors(&json)
        .map(|error| format!("{} at {}", error, error.instance_path()))
        .collect();
    assert!(errors.is_empty(), "{errors:#?}");
}

/// One value of each variant. The `match` makes the compiler point here when a
/// variant is added, so that it gets tested against the schema too.
fn every_event_type() -> Vec<EventData> {
    let all = vec![
        EventData::SessionStarted(SessionStarted {
            game_id: "eut2".to_owned(),
            game_version: "1.18".to_owned(),
            sdk_version: "1.1".to_owned(),
            game_build: Some("1.57.1.4s".to_owned()),
            mods: vec!["promods-map-v285".to_owned()],
        }),
        EventData::SessionEnded(SessionEnded {}),
    ];
    for data in &all {
        match data {
            EventData::SessionStarted(_) | EventData::SessionEnded(_) => {}
        }
    }
    assert_eq!(all.len(), KNOWN_TYPES.len());
    all
}
