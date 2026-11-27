use crate::internet;
use std::collections::HashMap;

#[derive(Debug, serde::Deserialize)]
pub struct Toml {
    #[serde(default)]
    pub metadata: Metadata,

    #[serde(default)]
    pub changes: Changes,
}

impl Default for Toml {
    fn default() -> Self {
        toml::from_str(include_str!("../default_config.toml"))
            .expect("The default config should always be valid!")
    }
}

#[derive(Default, Debug, serde::Deserialize)]
pub struct Metadata {
    pub name: Option<String>,
    pub version: Option<String>,
    pub game_version: Option<String>,
    pub version_type: Option<internet::VersionType>,
}

impl Default for Metadata {
    fn default() -> Self {
        Metadata {
            name: None,
            version: None,
            game_version: None,
            version_type: None,
        }
    }
}

#[derive(Default, Debug, serde::Deserialize)]
pub struct Changes(pub HashMap<String, Overwrite<SelectChange>>);

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
pub enum Overwrite<T = !> {
    #[serde(rename = "keep")]
    Keep,

    #[serde(rename = "remove")]
    Remove,

    #[serde(untagged)]
    Other(T),
}

impl<T> Overwrite<T> {
    pub fn as_ref(&self) -> Overwrite<&T> {
        match self {
            Overwrite::Keep => Overwrite::Keep,
            Overwrite::Remove => Overwrite::Remove,
            Overwrite::Other(value) => Overwrite::Other(value),
        }
    }
}

pub trait KeepFrom<Other>: Sized {
    fn keep_from(self, other: Other) -> Self;
}

impl<T, U: Into<T>> KeepFrom<Overwrite<U>> for Overwrite<T> {
    fn keep_from(self, other: Overwrite<U>) -> Self {
        use Overwrite::{Keep, Other, Remove};

        match (self, other) {
            (Keep, _) | (_, Keep) => Keep,
            (Other(left), _) => Other(left),
            (_, Other(right)) => Other(right.into()),
            (Remove, Remove) => Remove,
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[non_exhaustive]
pub struct SelectChange {
    pub language: Overwrite<Language>,
    pub texture: Overwrite<Texture>,
    pub json_file: Overwrite,
}

impl KeepFrom<SelectChange> for SelectChange {
    fn keep_from(self, other: SelectChange) -> Self {
        Self {
            language: self.language.keep_from(other.language),
            texture: self.texture.keep_from(other.texture),
            json_file: self.json_file.keep_from(other.json_file),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Language(pub HashMap<String, Overwrite<String>>);

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Texture(String);

impl Texture {
    pub fn get_texture_file_path(&self) -> &str {
        &self.0
    }
}
