use clap::Parser;
use snafu::ResultExt;
use std::{io::Read, path::PathBuf};
use tap::prelude::*;

const NAME: &str = "Matcha for Vanilla RP";

#[derive(Parser)]
#[command(name = NAME)]
#[command(version)]
#[command(about = "A short CLI to generate a vanilla-friendly resource pack out of the matcha one <3", long_about = None)]
struct Cli {
    toml: PathBuf,
    matcha: Option<PathBuf>,
}

#[derive(Debug, snafu::Snafu)]
enum TopError {
    #[snafu(context(false))]
    InvalidCliCall {
        #[snafu(source(from(exact)))]
        source: clap::Error,
    },

    UnableToOpenToml {
        source: std::io::Error,
    },

    #[snafu(context(false))]
    InvalidToml {
        #[snafu(source(from(exact)))]
        source: ::toml::de::Error,
    },

    UnableToOpenMatcha {
        source: std::io::Error,
    },

    UnableToDownloadMatcha {
        source: internet::DownloadError,
    },

    UnableToUnzipMatcha {
        source: zip::result::ZipError,
    },

    UnableToOpenCurrentDir {
        source: std::io::Error,
    },

    UnableToCreateFile {
        source: std::io::Error,
    },

    UnableToFindZipMatchaFile {
        source: zip::result::ZipError,
    },

    UnableToReadZipMatchaFile {
        source: std::io::Error,
    },

    UnableToWriteZippedFile {
        source: zip::result::ZipError,
    },
}

mod internet;
mod toml;

fn main() -> Result<(), TopError> {
    let Cli {
        toml: toml_path,
        matcha: matcha_path,
    } = Cli::try_parse()?;

    let toml: toml::Toml = ::toml::from_str(
        std::fs::read_to_string(toml_path)
            .context(UnableToOpenTomlSnafu)?
            .as_str(),
    )?;

    let mut matcha = matcha_path
        .map(std::fs::File::open)
        .map(|file| file.context(UnableToOpenMatchaSnafu))
        .unwrap_or_else(|| {
            internet::download_matcha(
                toml.metadata.version.as_deref(),
                toml.metadata.version_type,
                toml.metadata.game_version.as_deref(),
            )
            .context(UnableToDownloadMatchaSnafu)
        })?
        .pipe(std::sync::Arc::new)
        .pipe(zip::ZipArchive::new)
        .context(UnableToUnzipMatchaSnafu)?;

    let mut vanilla =
        std::env::current_dir()
            .context(UnableToOpenCurrentDirSnafu)?
            .tap_mut(|current_dir| {
                current_dir.push(toml.metadata.name.unwrap_or_else(
                    || match toml.metadata.version {
                        Some(version) => format!("{NAME} {version}"),
                        None => format!("{NAME}"),
                    },
                ))
            })
            .tap_mut(|current_file| _ = current_file.set_extension("zip"))
            .tap(|file| println!("{file:?}"))
            .pipe(std::fs::File::create)
            .context(UnableToCreateFileSnafu)?
            .pipe(zip::ZipWriter::new_stream);

    for file_name in matcha.clone().file_names().filter_map(Result::ok) {
        let file_path = &*file_name;

        if !file_path.ends_with('/') && skip_file(file_path, &toml.changes) {
            continue;
        }

        let mut file = matcha
            .by_name(file_path)
            .context(UnableToFindZipMatchaFileSnafu)?;

        let data = {
            let mut data = Vec::new();
            file.read_to_end(&mut data)
                .context(UnableToReadZipMatchaFileSnafu)?;
            data
        };

        let prepared_file = zip::PreparedZipFile::from_data(file_path, file.options(), &data)
            .context(UnableToWriteZippedFileSnafu)?;

        vanilla
            .add_prepared_file(prepared_file)
            .context(UnableToWriteZippedFileSnafu)?;
    }

    Ok(())
}

fn skip_file(file: &str, toml: &toml::Changes) -> bool {
    todo!()
}
