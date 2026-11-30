use std::path::PathBuf;

pub struct Storage {
    pub alias: String,
    pub port: u16,

    pub config_dir: PathBuf,
    pub download_dir: PathBuf,
}

impl Storage {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            alias: default_alias(),
            port: 51117,
            config_dir: default_config_dir()?,
            download_dir: default_download_dir(),
        })
    }
}

fn default_alias() -> String {
    gethostname::gethostname()
        .to_string_lossy()
        .to_string()
}

fn default_config_dir() -> anyhow::Result<PathBuf> {
    let dir = dirs::home_dir().map(|home| home.join(".config"))
        .unwrap_or_else(|| PathBuf::from("./.config"))
        .join("byteshare-cli");

    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn default_download_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| PathBuf::from("."))
}