//! Wire protocol shared by the daemon and the teaching console.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum TeacherRequest {
    TeachWord {
        word: String,
        features: BTreeMap<String, String>,
    },
    Correct {
        word: String,
        features: BTreeMap<String, String>,
    },
    Ask {
        word: String,
    },
    Command {
        text: String,
    },
    Status,
}

#[derive(Clone, Debug, Serialize)]
pub struct ApiResponse {
    pub ok: bool,
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl ApiResponse {
    pub fn ok(message: impl Into<String>, data: Option<Value>) -> Self {
        Self {
            ok: true,
            message: message.into(),
            data,
        }
    }

    pub fn error(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            message: message.into(),
            data: None,
        }
    }
}
