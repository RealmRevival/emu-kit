// SPDX-License-Identifier: AGPL-3.0-only
//! Shared HTTP JSON wire contract for emulator status and GM command bridges.
//!
//! Compatible with `emu-launcher-core::gm_bridge`:
//! - `GET /api/status` -> [`ServerStatus`]
//! - `POST /api/gm/command` with [`GmCommandRequest`] -> [`GmCommandReply`]

use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

/// An online character reported by `GET /api/status`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct OnlinePlayer {
    pub name: String,
    #[serde(default)]
    pub char_id: i64,
    #[serde(default)]
    pub level: i32,
    #[serde(default)]
    pub client_port: u16,
    #[serde(default)]
    pub active_quests: Vec<String>,
    #[serde(default)]
    pub completed_quests: Vec<String>,
}

/// Snapshot returned by `GET /api/status`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct ServerStatus {
    #[serde(default)]
    pub server: String,
    #[serde(default)]
    pub players: Vec<OnlinePlayer>,
    #[serde(default)]
    pub live_commands: Vec<String>,
}

/// Payload sent to `POST /api/gm/command`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct GmCommandRequest {
    #[serde(default)]
    pub player: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub char_id: Option<i64>,
    #[serde(default)]
    pub command: String,
}

/// Response returned by `POST /api/gm/command`.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct GmCommandReply {
    #[serde(default = "default_true")]
    pub ok: bool,
    #[serde(default)]
    pub message: String,
}

impl GmCommandReply {
    pub fn ok(message: impl Into<String>) -> Self {
        Self {
            ok: true,
            message: message.into(),
        }
    }

    pub fn err(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_status_and_command() {
        let status = ServerStatus {
            server: "Test".into(),
            players: vec![OnlinePlayer {
                name: "Alice".into(),
                char_id: 7,
                level: 60,
                client_port: 54321,
                active_quests: vec!["q1".into()],
                completed_quests: vec![],
            }],
            live_commands: vec!["gold".into()],
        };
        let encoded = serde_json::to_string(&status).unwrap();
        let decoded: ServerStatus = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, status);

        let req: GmCommandRequest =
            serde_json::from_str(r#"{"player":"Alice","command":"!gold 100"}"#).unwrap();
        assert_eq!(req.player, "Alice");
        assert_eq!(req.char_id, None);
        assert_eq!(req.command, "!gold 100");

        let reply: GmCommandReply = serde_json::from_str(r#"{"message":"ok"}"#).unwrap();
        assert!(reply.ok);
        assert_eq!(reply.message, "ok");
    }
}
