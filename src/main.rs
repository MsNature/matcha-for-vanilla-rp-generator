use clap::Parser;
use snafu::ResultExt;
use std::path::PathBuf;
use tap::prelude::*;

const NAME: &str = "Matcha for Vanilla RP";

#[derive(Parser)]
#[command(name = NAME)]
#[command(version)]
#[command(about = "A short CLI to generate a vanilla-friendly resource pack out of the matcha one <3", long_about = None)]
struct Cli {
    #[arg(long, short_alias = 'c', alias = "config")]
    toml: Option<PathBuf>,

    #[arg(long, short_alias = 's', alias = "source")]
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

    TransferError {
        source: transfer::TransferError,
    },
}

mod internet;
mod toml;
mod transfer;

fn main() -> Result<(), TopError> {
    let Cli {
        toml: toml_path,
        matcha: matcha_path,
    } = Cli::try_parse()?;

    let toml: toml::Toml = toml_path
        .map(|toml_path| -> Result<_, TopError> {
            ::toml::from_str(
                std::fs::read_to_string(toml_path)
                    .context(UnableToOpenTomlSnafu)?
                    .as_str(),
            )
            .map_err(Into::into)
        })
        .unwrap_or_else(|| Ok(toml::Toml::default()))?;

    let matcha = matcha_path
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

    let vanilla =
        std::env::current_dir()
            .context(UnableToOpenCurrentDirSnafu)?
            .tap_mut(|current_dir| {
                current_dir.push(toml.metadata.name.unwrap_or_else(
                    || match toml.metadata.version {
                        Some(version) => format!("{NAME} {version}.zip"),
                        None => format!("{NAME}.zip"),
                    },
                ))
            })
            .tap_mut(|current_file| _ = current_file.set_extension("zip"))
            .tap(|file| println!("{file:?}"))
            .pipe(std::fs::File::create)
            .context(UnableToCreateFileSnafu)?
            .pipe(zip::ZipWriter::new_stream);

    transfer::main(toml.changes, matcha, vanilla).context(TransferSnafu)
}
