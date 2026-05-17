use serde::{Deserialize, Serialize};
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum MacroMode {
    Once,
    Hold,
    Toggle,
}

#[derive(Debug, Deserialize, PartialEq, Serialize, Clone)]
#[serde(rename_all = "snake_case")]
pub enum LayerMode {
    Shift,
    Set,
}
