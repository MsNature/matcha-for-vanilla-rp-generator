use std::io::Read;

const URL: &str = "https://api.modrinth.com/v2/project/matcha-flavoured/version";

const USER_AGENT: &str = concat!(
    "https://github.com/MsNature/",
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (msnature870@gmail.com)"
);

#[derive(Debug, serde::Deserialize)]
struct Version {
    version_number: Option<String>,
    game_versions: Vec<String>,
    version_type: Option<VersionType>,
    id: String,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
enum VersionType {
    Release,
    Beta,
    Alpha,
}

// may change the type later and refactor main a bit with some enum shananagains
pub fn download_matcha(requested_version: Option<&str>) -> Result<std::fs::File, reqwest::Error> {
    let client = reqwest::blocking::ClientBuilder::new()
        .user_agent(format!("{USER_AGENT}/loaders=[\"minecraft\"]"))
        .build()?;

    let versions: Vec<Version> = client
        .get(URL)
        .timeout(std::time::Duration::from_mins(1))
        .send()?
        .json()?;

    println!("{versions:#?}");

    todo!()
}
