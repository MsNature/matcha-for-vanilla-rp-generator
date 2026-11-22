use std::io::Write;

use snafu::ResultExt;

const URL: &str = "https://api.modrinth.com/v2/project/matcha-flavoured/version";

const USER_AGENT: &str = concat!(
    "https://github.com/MsNature/",
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (msnature870@gmail.com)"
);

const TIMEOUT: std::time::Duration = std::time::Duration::from_mins(1);

#[derive(Debug, serde::Deserialize)]
struct Version {
    version_number: Option<String>,
    game_versions: Vec<String>,
    version_type: Option<VersionType>,
    files: Vec<FileUrl>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum VersionType {
    Release,
    Beta,
    Alpha,
}

#[derive(Debug, serde::Deserialize)]
struct FileUrl {
    url: String,
    primary: bool,
}

#[derive(Debug, snafu::Snafu)]
pub enum DownloadError {
    #[snafu(context(false))]
    Reqwest {
        #[snafu(source(from(exact)))]
        source: reqwest::Error,
    },

    MalformedVersionRequest {
        requested_version: Option<String>,
        version_type: Option<VersionType>,
        game_version: Option<String>,
    },

    CouldNotCreateTempZipFile {
        source: std::io::Error,
    },

    CouldNotWriteToTempZipFile {
        source: std::io::Error,
    },
}

// may change the type later and refactor main a bit with some enum shananagains
pub fn download_matcha(
    requested_version: Option<&str>,
    version_type: Option<VersionType>,
    game_version: Option<&str>,
) -> Result<std::fs::File, DownloadError> {
    let client = reqwest::blocking::ClientBuilder::new()
        .user_agent(USER_AGENT)
        .build()?;

    let versions: Vec<Version> = client
        .get(format!("{URL}?loaders=[\"minecraft\", \"datapack\"]"))
        .timeout(TIMEOUT)
        .send()?
        .json()?;

    // this is NOT perfect
    // but most of the time you will just want the latest version :p
    let selected_version = match versions.into_iter().find(|version| {
        version
            .version_number
            .as_deref()
            .is_some_and(|s| !s.contains("+dp"))
            && requested_version.is_none_or(|requested_version| {
                version
                    .version_number
                    .as_deref()
                    .is_some_and(|s| s.contains(requested_version))
            })
            && (version_type.is_none() || version_type == version.version_type)
            && game_version.is_none_or(|game_version| {
                version
                    .game_versions
                    .iter()
                    .map(std::ops::Deref::deref)
                    .find(|v| v == &game_version)
                    .is_some()
            })
    }) {
        Some(selected_version) => selected_version,
        None => {
            return Err(DownloadError::MalformedVersionRequest {
                requested_version: requested_version.map(String::from),
                game_version: game_version.map(String::from),
                version_type,
            });
        }
    };

    let file_url = 'a: {
        let mut files = selected_version.files.into_iter();

        let first_file = files.next().expect("The file list *can not* be empty");

        if first_file.primary {
            break 'a first_file.url;
        }

        files
            .find(|file| file.primary)
            .map(|file| file.url)
            .unwrap_or(first_file.url)
    };

    let mut file_data = std::io::Read::bytes(client.get(file_url).timeout(TIMEOUT).send()?);

    let mut file = tempfile::tempfile().context(CouldNotCreateTempZipFileSnafu)?;

    const CHUNK_SIZE: usize = 64;

    loop {
        let remaining = (&mut file_data)
            .take(CHUNK_SIZE)
            .collect::<Result<Vec<u8>, _>>()
            .context(CouldNotWriteToTempZipFileSnafu)?;

        file.write_all(&remaining)
            .context(CouldNotWriteToTempZipFileSnafu)?;

        if remaining.len() < CHUNK_SIZE {
            break;
        }
    }

    Ok(file)
}
