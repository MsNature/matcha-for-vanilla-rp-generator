use crate::internet;
use std::collections::HashMap;

mod default {
    pub static CONFIG: &'static str = include_str!("default/config.toml");

    pub static FOOD_FULL: &[u8; 625] = include_bytes!("default/food_full.png");
    pub static FOOD_HALF: &[u8; 640] = include_bytes!("default/food_half.png");
    pub static FOOD_EMPTY: &[u8; 626] = include_bytes!("default/food_empty.png");
}

#[derive(Debug, serde::Deserialize)]
pub struct Toml {
    #[serde(default)]
    pub metadata: Metadata,

    #[serde(default)]
    pub changes: Changes,
}

impl Default for Toml {
    fn default() -> Self {
        toml::from_str(default::CONFIG).expect("The default config should always be valid!")
    }
}

#[derive(Debug, serde::Deserialize)]
pub struct Metadata {
    pub name: Option<String>,
    pub version: Option<std::sync::Arc<str>>,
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

pub trait KeepFrom<Other = Self>: Sized {
    fn keep_from(self, other: Other) -> Self;
}

impl<T: KeepFrom> KeepFrom<Option<T>> for T {
    fn keep_from(self, other: Option<T>) -> Self {
        match other {
            Some(value) => self.keep_from(value),
            None => self,
        }
    }
}

impl<T: KeepFrom> KeepFrom<T> for Option<T> {
    fn keep_from(self, other: T) -> Self {
        match self {
            Some(value) => Some(value.keep_from(other)),
            None => Some(other),
        }
    }
}

impl<T: KeepFrom> KeepFrom<Option<T>> for Option<T> {
    fn keep_from(self, other: Option<T>) -> Self {
        match (self, other) {
            (Some(value), Some(other)) => Some(value.keep_from(other)),
            (Some(value), None) => Some(value),
            (None, Some(other)) => Some(other),
            (None, None) => None,
        }
    }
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
    pub language: Option<Overwrite<Language>>,
    pub texture: Option<Overwrite<Texture>>,
    pub json_file: Option<Overwrite>,
}

impl KeepFrom for SelectChange {
    fn keep_from(self, other: SelectChange) -> Self {
        Self {
            language: self.language.keep_from(other.language),
            texture: self.texture.keep_from(other.texture),
            json_file: self.json_file.keep_from(other.json_file),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Language {
    regex: regex::RegexSet,
    values: Vec<Overwrite<std::sync::Arc<str>>>,
}

impl Language {
    pub fn get(&self, language_id: &str) -> Option<Overwrite<std::sync::Arc<str>>> {
        self.regex
            .matches(language_id)
            .into_iter()
            .map(|idx| self.values[idx].clone())
            .take(1)
            .next()
    }
}

impl<'a> serde::Deserialize<'a> for Language {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'a>,
    {
        let data: HashMap<String, Overwrite<std::sync::Arc<str>>> =
            serde::Deserialize::deserialize(deserializer)?;

        let mut regex = Vec::with_capacity(data.len());
        let mut values = Vec::with_capacity(data.len());

        for (pattern, value) in data {
            regex.push(pattern);
            values.push(value);
        }

        Ok(Language {
            regex: regex::RegexSet::new(regex).map_err(serde::de::Error::custom)?,
            values,
        })
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct Texture(String);

impl Texture {
    pub fn get_texture_file_path(&self) -> &str {
        &self.0
    }
}
