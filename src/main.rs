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

    UnableToUnzipMatcha {
        source: zip::result::ZipError,
    },
}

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

    let matcha = matcha_path
        .map(std::fs::File::open)
        .unwrap_or_else(|| todo!("Dowloading latest matcha from modrinth.com"))
        .context(UnableToOpenMatchaSnafu)?
        .pipe(zip::ZipArchive::new)
        .context(UnableToUnzipMatchaSnafu)?;

    println!("\n{toml:#?}\n\n{matcha:#?}\n");

    Ok(())
}
