use crate::builtin;
use crate::toml::{self, KeepFrom, Overwrite, SelectChange as RawSelectChange};
use snafu::ResultExt;
use std::io::Read;

#[derive(Debug, snafu::Snafu)]
pub enum TransferError {
    UnableToFindZipMatchaFile { source: zip::result::ZipError },

    UnableToReadZipMatchaFile { source: std::io::Error },

    UnableToWritePrezippedFile { source: zip::result::ZipError },

    UnableToCreateZippedFile { source: zip::result::ZipError },

    UnableToReadNewFile { source: std::io::Error },

    UnableToZipNewFile { source: std::io::Error },

    UnableToDeserializeLangFile { source: serde_json::Error },

    UnableToSerializeLangFile { source: serde_json::Error },

    UnknownBuiltinFile { file_name: String },

    MalformedRegex { source: regex::Error },
}

pub fn main(
    raw_changes: crate::toml::Changes,
    mut matcha: zip::ZipArchive<impl std::io::Read + std::io::Seek + Clone>,
    mut vanilla: zip::ZipWriter<impl std::io::Write + std::io::Seek>,
) -> Result<(), TransferError> {
    let changes = AllChanges::new(raw_changes).context(MalformedRegexSnafu)?;

    let lang_regex = regex::regex!(".+/lang(?:uage)?s?/.+");

    for file_path in matcha.clone().file_names().filter_map(Result::ok) {
        let file_path = &*file_path;

        if lang_regex.is_match(file_path) {
            std::hint::cold_path();

            let file = matcha
                .by_name(file_path)
                .context(UnableToFindZipMatchaFileSnafu)?;
            let options = file.options();

            let language_id = file_path
                .split('/')
                .last()
                .expect("There should always be a language id")
                .trim_suffix(".json");

            let write_file = |lang_data| {
                use std::io::Write;

                vanilla
                    .start_file_from_path(file_path, options)
                    .context(UnableToCreateZippedFileSnafu)?;

                serde_json::to_writer(&mut vanilla, &lang_data)
                    .context(UnableToSerializeLangFileSnafu)?;

                vanilla.flush().context(UnableToZipNewFileSnafu)
            };

            handle_language_file(language_id, &changes, file, write_file)?;
        } else {
            let write_file = |new_file_path: Option<&str>| match new_file_path {
                None => {
                    let mut file = matcha
                        .by_name(file_path)
                        .context(UnableToFindZipMatchaFileSnafu)?;

                    let mut data = Vec::with_capacity(file.size() as usize);
                    file.read_to_end(&mut data)
                        .context(UnableToReadZipMatchaFileSnafu)?;

                    let prep_file =
                        zip::PreparedZipFile::from_data(file_path, file.options(), &data)
                            .context(UnableToWritePrezippedFileSnafu)?;

                    vanilla
                        .add_prepared_file(prep_file)
                        .context(UnableToWritePrezippedFileSnafu)
                }
                Some(new_file_path) => {
                    std::hint::cold_path();

                    use std::io::Write;

                    let options = matcha
                        .by_name(file_path)
                        .context(UnableToFindZipMatchaFileSnafu)?
                        .options();

                    let data = match new_file_path.strip_prefix("builtin:") {
                        Some(builtin_file_name) => match builtin::get_data(builtin_file_name) {
                            None => {
                                return Err(TransferError::UnknownBuiltinFile {
                                    file_name: builtin_file_name.to_string(),
                                });
                            }
                            Some(data) => data,
                        },
                        None => &std::fs::read(new_file_path).context(UnableToReadNewFileSnafu)?,
                    };

                    vanilla
                        .start_file_from_path(file_path, options)
                        .context(UnableToCreateZippedFileSnafu)?;

                    vanilla.write_all(data).context(UnableToZipNewFileSnafu)?;

                    vanilla.flush().context(UnableToZipNewFileSnafu)
                }
            };

            handle_normal_file(file_path, &changes, write_file)?;
        }
    }

    Ok(())
}

fn handle_normal_file<'a>(
    file_path: &str,
    changes: &'a AllChanges,
    write_file: impl FnOnce(Option<&'a str>) -> Result<(), TransferError> + 'a,
) -> Result<(), TransferError> {
    let overwrite = changes.does_overwrite(file_path.split('/').last().unwrap_or(""));
    use Overwrite::{Keep, Other, Remove};

    match overwrite {
        Keep => write_file(None),
        Remove => Ok(()),
        Other(SelectChange {
            language: _,
            texture,
            json_file,
        }) => {
            if file_path.ends_with(".json") {
                return match json_file {
                    None | Some(Keep) => write_file(None),
                    Some(Remove) => Ok(()),
                };
            }

            if file_path.contains("/textures/") || file_path.contains("/texture/") {
                return match texture {
                    None | Some(Keep) => write_file(None),
                    Some(Other(texture)) => write_file(Some(texture.get_texture_file_path())),
                    Some(Remove) => Ok(()),
                };
            }

            Ok(())
        }
    }
}

fn handle_language_file<'a>(
    language_id: &str,
    changes: &'a AllChanges,
    file_data: impl Read,
    write_file: impl FnOnce(
        std::collections::HashMap<std::sync::Arc<str>, std::sync::Arc<str>>,
    ) -> Result<(), TransferError>
    + 'a,
) -> Result<(), TransferError> {
    let mut lang_data: std::collections::HashMap<std::sync::Arc<str>, std::sync::Arc<str>> =
        serde_json::from_reader(file_data).context(UnableToDeserializeLangFileSnafu)?;

    let mut marked_for_removal = Vec::new();

    for (id, name) in &mut lang_data {
        let Some(checked_id) = id.rsplit('.').find(|id| changes.any_matches(id)) else {
            continue;
        };

        match changes.does_overwrite(checked_id) {
            Overwrite::Keep => (),
            Overwrite::Remove => marked_for_removal.push(id.clone()),
            Overwrite::Other(SelectChange { language, .. }) => {
                match language.unwrap_or(Overwrite::Keep) {
                    Overwrite::Keep => (),
                    Overwrite::Remove => marked_for_removal.push(id.clone()),
                    Overwrite::Other(language) => {
                        if let Some(new_name) = language.get(language_id) {
                            match new_name {
                                Overwrite::Keep => (),
                                Overwrite::Remove => marked_for_removal.push(id.clone()),
                                Overwrite::Other(new_name_fr_fr_this_time) => {
                                    *name = new_name_fr_fr_this_time.clone()
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    for id in marked_for_removal {
        let _ = lang_data.remove(&id);
    }

    write_file(lang_data)
}

#[derive(Debug)]
struct AllChanges {
    keep: regex::RegexSet,
    remove: regex::RegexSet,
    select: SelectChanges,
}

impl AllChanges {
    fn new(raw_changes: crate::toml::Changes) -> Result<Self, regex::Error> {
        let mut keep = Vec::new();
        let mut remove = Vec::with_capacity(raw_changes.0.len());
        let mut select_changes_patterns = Vec::new();
        let mut select_changes = Vec::new();

        for (pattern, overwrite) in raw_changes.0.into_iter() {
            match overwrite {
                Overwrite::Keep => keep.push(pattern),
                Overwrite::Remove => remove.push(pattern),
                Overwrite::Other(select_change) => {
                    select_changes_patterns.push(pattern);
                    select_changes.push(select_change)
                }
            }
        }

        Ok(AllChanges {
            keep: regex::RegexSet::new(keep)?,
            remove: regex::RegexSet::new(remove)?,
            select: SelectChanges {
                regex: regex::RegexSet::new(select_changes_patterns)?,
                changes: select_changes,
            },
        })
    }

    fn does_overwrite<'s>(&'s self, file_name: &str) -> Overwrite<SelectChange<'s>> {
        if self.keep.is_match(file_name) {
            return Overwrite::Keep;
        }

        if let Some(select_change) = self.select.get_change(file_name) {
            return Overwrite::Other(select_change);
        }

        if self.remove.is_match(file_name) {
            return Overwrite::Remove;
        }

        Overwrite::Keep
    }

    fn any_matches(&self, file_name: &str) -> bool {
        self.keep.is_match(file_name)
            || self.remove.is_match(file_name)
            || self.select.regex.is_match(file_name)
    }
}

#[derive(Debug)]
struct SelectChanges {
    regex: regex::RegexSet,
    changes: Vec<RawSelectChange>,
}

impl SelectChanges {
    fn get_change<'s>(&'s self, pattern: &str) -> Option<SelectChange<'s>> {
        if !self.regex.is_match(pattern) {
            return None;
        }

        Some(
            self.regex
                .matches(pattern)
                .iter()
                .map(|id| &self.changes[id])
                .fold(SelectChange::DO_NOTHING, KeepFrom::keep_from),
        )
    }
}

#[derive(Debug)]
struct SelectChange<'a> {
    language: Option<Overwrite<&'a toml::Language>>,
    texture: Option<Overwrite<&'a toml::Texture>>,
    json_file: Option<Overwrite>,
}

impl<'a> SelectChange<'a> {
    const DO_NOTHING: Self = Self {
        language: None,
        texture: None,
        json_file: None,
    };

    fn keep_from(self, raw_select_change: &'a RawSelectChange) -> Self {
        Self {
            language: self
                .language
                .keep_from(raw_select_change.language.as_ref().map(Overwrite::as_ref)),
            texture: self
                .texture
                .keep_from(raw_select_change.texture.as_ref().map(Overwrite::as_ref)),
            json_file: self.json_file.keep_from(raw_select_change.json_file),
        }
    }
}

impl<'a> From<&'a RawSelectChange> for SelectChange<'a> {
    fn from(raw_select_change: &'a RawSelectChange) -> Self {
        Self {
            language: raw_select_change.language.as_ref().map(Overwrite::as_ref),
            texture: raw_select_change.texture.as_ref().map(Overwrite::as_ref),
            json_file: raw_select_change.json_file,
        }
    }
}

impl<'a, 'b: 'a> KeepFrom<SelectChange<'b>> for SelectChange<'a> {
    fn keep_from(self, other: SelectChange<'b>) -> Self {
        Self {
            language: self.language.keep_from(other.language),
            texture: self.texture.keep_from(other.texture),
            json_file: self.json_file.keep_from(other.json_file),
        }
    }
}

impl<'a, 'b: 'a> KeepFrom<&'b RawSelectChange> for SelectChange<'a> {
    fn keep_from(self, other: &'b RawSelectChange) -> Self {
        self.keep_from(other.into())
    }
}
