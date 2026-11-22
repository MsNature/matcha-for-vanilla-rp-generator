use crate::internet;
use std::collections::HashMap;

#[derive(Debug, serde::Deserialize)]
pub struct Toml {
    #[serde(default)]
    pub metadata: Metadata,

    #[serde(default)]
    pub changes: Changes,
}

#[derive(Debug, serde::Deserialize)]
pub struct Metadata {
    pub name: Option<String>,
    pub version: Option<String>,
    pub game_version: Option<String>,
    pub version_type: Option<internet::VersionType>,

    #[serde(default = "Overwrite::keep")]
    pub klei_lang_items: Overwrite,
}

impl Default for Metadata {
    fn default() -> Self {
        Metadata {
            name: None,
            version: None,
            game_version: None,
            version_type: None,
            klei_lang_items: Overwrite::Keep,
        }
    }
}

#[derive(Default, Debug, serde::Deserialize)]
pub struct Changes(pub HashMap<String, Overwrite<SelectChange>>);

#[derive(Debug, serde::Deserialize)]
pub enum Overwrite<T = !> {
    #[serde(rename = "keep")]
    Keep,

    #[serde(rename = "remove")]
    Remove,

    #[serde(untagged)]
    Other(T),
}

impl Overwrite {
    const fn keep() -> Self {
        Self::Keep
    }
}

#[derive(Default, Debug, serde::Deserialize)]
#[non_exhaustive]
pub struct SelectChange {}
