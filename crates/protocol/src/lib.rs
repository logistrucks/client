//! Wire format of the batches the plugin sends to the platform (protocol v1).
//!
//! The plugin records raw facts; the platform stores them untouched and derives
//! everything else (ADR 0003). The normative definition of the format is the
//! JSON Schema in `schema/v1/batch.schema.json`; the shared fixtures in
//! `fixtures/v1` are validated by both the Rust and the PHP test suites.
//!
//! Units: positions in game-world metres, distances in km, masses in kg, money
//! as integers in the game currency, game time in minutes, wall-clock times in
//! milliseconds since the Unix epoch (UTC).

use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Version of the protocol implemented by this crate.
pub const PROTOCOL_VERSION: u32 = 1;

/// JSON Schema describing a v1 batch.
pub const BATCH_SCHEMA_V1: &str = include_str!("../schema/v1/batch.schema.json");

/// A batch of events, as sent to `POST /api/v1/ingest`.
///
/// The envelope describes the sender at send time. Events may be older: the
/// local journal can replay events recorded by a previous plugin or game
/// version, which is why `session.started` carries its own versions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Batch {
    /// Always [`PROTOCOL_VERSION`] for this crate.
    pub protocol_version: u32,
    /// Plugin version (`SemVer`).
    pub plugin_version: String,
    /// SDK game identifier: `eut2` or `ats`.
    pub game_id: String,
    /// Telemetry schema version of the game, as reported by the SDK (`1.18`).
    pub game_version: String,
    /// Telemetry API version negotiated with the SDK (`1.1`).
    pub sdk_version: String,
    /// Machine clock when the batch was sent, in Unix milliseconds.
    pub sent_at: i64,
    /// Events, in recording order.
    pub events: Vec<Event>,
}

/// One raw fact recorded by the plugin.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Event {
    /// `UUIDv7`, time-ordered; makes sending idempotent.
    pub id: Uuid,
    /// Per-machine counter, used to spot gaps.
    pub seq: u64,
    /// One session per game launch (`UUIDv7`).
    pub session_id: Uuid,
    /// Machine clock in Unix milliseconds; corrected server-side.
    pub occurred_at: i64,
    /// Game time in minutes; orders the events of a profile. `None` while no
    /// profile is loaded (main menu).
    pub game_time: Option<u32>,
    /// Game profile; always `None` until spike S1 is resolved.
    pub profile: Option<String>,
    /// Event type and its payload.
    #[serde(flatten)]
    pub data: EventData,
}

impl Event {
    /// Builds an event stamped now, with a fresh `UUIDv7`.
    #[must_use]
    pub fn now(seq: u64, session_id: Uuid, game_time: Option<u32>, data: EventData) -> Self {
        Self {
            id: Uuid::now_v7(),
            seq,
            session_id,
            occurred_at: unix_millis(SystemTime::now()),
            game_time,
            profile: None,
            data,
        }
    }
}

/// Event types known to this version of the crate.
///
/// The platform also accepts and stores types it does not know yet (ADR 0003),
/// so adding a variant never breaks older servers' storage.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum EventData {
    /// The game loaded the plugin.
    #[serde(rename = "session.started")]
    SessionStarted(SessionStarted),
    /// The game is unloading the plugin.
    #[serde(rename = "session.ended")]
    SessionEnded(SessionEnded),
}

/// Payload of `session.started`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionStarted {
    /// SDK game identifier: `eut2` or `ats`.
    pub game_id: String,
    /// Telemetry schema version of the game.
    pub game_version: String,
    /// Telemetry API version.
    pub sdk_version: String,
    /// Full game build read from `game.log.txt` (`1.57.1.4s`), when found.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game_build: Option<String>,
    /// Mods loaded for the session, read from `game.log.txt` (ADR 0004).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub mods: Vec<String>,
}

/// Payload of `session.ended`: empty for now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionEnded {}

/// Converts a wall-clock time into Unix milliseconds, clamping times before the
/// epoch to zero.
#[must_use]
pub fn unix_millis(time: SystemTime) -> i64 {
    time.duration_since(UNIX_EPOCH).map_or(0, |elapsed| {
        i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_get_time_ordered_ids() {
        let session = Uuid::now_v7();
        let first = Event::now(1, session, None, EventData::SessionEnded(SessionEnded {}));
        let second = Event::now(2, session, None, EventData::SessionEnded(SessionEnded {}));
        assert_eq!(first.id.get_version_num(), 7);
        assert!(first.id < second.id);
    }

    #[test]
    fn type_and_payload_sit_next_to_common_fields() {
        let event = Event {
            id: Uuid::nil(),
            seq: 3,
            session_id: Uuid::nil(),
            occurred_at: 0,
            game_time: Some(42),
            profile: None,
            data: EventData::SessionEnded(SessionEnded {}),
        };
        let json = serde_json::to_value(&event).unwrap();
        assert_eq!(json["type"], "session.ended");
        assert_eq!(json["payload"], serde_json::json!({}));
        assert_eq!(json["game_time"], 42);
        assert!(json["profile"].is_null());
    }

    #[test]
    fn times_before_the_epoch_clamp_to_zero() {
        let before = UNIX_EPOCH - std::time::Duration::from_secs(1);
        assert_eq!(unix_millis(before), 0);
    }
}
