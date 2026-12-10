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

    let vanilla = std::env::current_dir()
        .context(UnableToOpenCurrentDirSnafu)?
        .tap_mut(|current_dir| {
            current_dir.push(toml.metadata.name.unwrap_or_else(|| {
                match get_version(toml.metadata.version.clone(), &mut matcha) {
                    Some(version) => format!("{NAME} {version}.zip"),
                    None => format!("{NAME}.zip"),
                }
            }))
        })
        .tap_mut(|current_file| _ = current_file.set_extension("zip"))
        .tap(|file| println!("{file:?}"))
        .pipe(std::fs::File::create)
        .context(UnableToCreateFileSnafu)?
        .pipe(zip::ZipWriter::new_stream);

    transfer::main(toml.changes, matcha, vanilla).context(TransferSnafu)
}

fn get_version<'a>(
    toml_version: Option<std::sync::Arc<str>>,
    matcha: &'a mut zip::ZipArchive<impl std::io::Read + std::io::Seek>,
) -> Option<std::sync::Arc<str>> {
    if toml_version.is_some() {
        return toml_version;
    }

    let file = matcha
        .by_path("/pack.mcmeta")
        .expect("The pack.mcmeta file should always be avalible");

    #[derive(serde::Deserialize)]
    struct PackMcmeta {
        pack: Pack,
    }

    #[derive(serde::Deserialize)]
    struct Pack {
        description: [Line; 3],
    }

    #[derive(serde::Deserialize)]
    struct Line {
        text: std::sync::Arc<str>,
    }

    let pack_mcmeta: PackMcmeta = serde_json::from_reader(file)
        .expect("The pack.mcmeta file should always respect a certain format");

    pack_mcmeta
        .pack
        .description
        .last()
        .map(|line| line.text.clone())
}

pub mod builtin {
    pub static CONFIG: &'static str = include_str!("default/config.toml");

    macro_rules! insert_files {
        ( $( $name:ident = $path:literal )+ ) => {
            $(
                pub static $name: &[u8] = include_bytes!(concat!("default/", $path));
            )+

            pub fn get_data(file_name: &str) -> Option<&'static [u8]> {
                match file_name {
                    $(
                        $path => Some($name),
                    )+
                    _ => None,
                }
            }
        };
    }

    insert_files! {
        FOOD_FULL = "food_full.png"
        FOOD_HALF = "food_half.png"
        FOOD_EMPTY = "food_empty.png"
        FOOD_FULL_HUNGER = "food_full_hunger.png"
        FOOD_HALF_HUNGER = "food_half_hunger.png"
        FOOD_EMPTY_HUNGER = "food_empty_hunger.png"
        XP_BAR_PROGRESS = "experience_bar_progress.png"
        XP_BAR_BACKGROUND = "experience_bar_background.png"
    }
}
