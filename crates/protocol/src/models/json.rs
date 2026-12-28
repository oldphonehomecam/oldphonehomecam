//! A message as the text it travels as.

use crate::models::message::Msg;
use crate::models::reason::Reason;

impl Msg {
    pub fn to_json(&self) -> String {
        serde_json::to_string(self).expect("messages serialize")
    }
    pub fn from_json(s: &str) -> Result<Self, String> {
        serde_json::from_str(s).map_err(|e| e.to_string())
    }
    /// The reply to request `id`: its data, or why not.
    pub fn reply(id: u32, r: Result<serde_json::Value, Reason>) -> Self {
        match r {
            Ok(data) => Self::Reply {
                id,
                ok: true,
                error: None,
                data,
            },
            Err(e) => Self::Reply {
                id,
                ok: false,
                error: Some(e),
                data: serde_json::Value::Null,
            },
        }
    }
}
