// SPDX-License-Identifier: AGPL-3.0-only
//! Shared HTTP JSON wire contract for emulator status and GM command bridges.
//!
//! Compatible with `emu-launcher-core::gm_bridge`:
//! - `GET /api/status` -> [`ServerStatus`] (or a game-specific status payload)
//! - `POST /api/gm/command` with [`GmCommandRequest`] -> [`GmCommandReply`]

use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

/// Minimal online character entry reported by `GET /api/status`.
///
/// Games that expose extra fields (level, zone, quests, client port, etc.)
/// should define their own player/status structs.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct OnlinePlayer {
    pub name: String,
}

/// Minimal snapshot returned by `GET /api/status`.
#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(bound(deserialize = "P: Deserialize<'de>"))]
pub struct ServerStatus<P = OnlinePlayer> {
    #[serde(default)]
    pub server: String,
    #[serde(default = "Vec::new")]
    pub players: Vec<P>,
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
            }],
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
