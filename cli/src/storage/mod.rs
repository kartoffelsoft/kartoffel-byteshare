use rand::RngExt;
use std::path::PathBuf;

pub struct Storage {
    pub id: u32,
    pub alias: String,
    pub http_port: u16,
    pub discovery_port: u16,
    pub fingerprint: String,

    pub config_dir: PathBuf,
    pub download_dir: PathBuf,
}

impl Storage {
    pub fn new() -> anyhow::Result<Self> {
        let id = rand::rng().random_range(100_000_000..=999_999_999);
        let alias = default_alias();
        let http_port = 51117;
        let discovery_port = 51117;
        let fingerprint = format!("{id:#010X}");

        Ok(Self {
            id,
            alias,
            http_port,
            discovery_port,
            fingerprint,
            config_dir: default_config_dir()?,
            download_dir: default_download_dir(),
        })
    }
}

fn default_alias() -> String {
    gethostname::gethostname().to_string_lossy().to_string()
}

fn default_config_dir() -> anyhow::Result<PathBuf> {
    let dir = dirs::home_dir()
        .map(|home| home.join(".config"))
        .unwrap_or_else(|| PathBuf::from("./.config"))
        .join("byteshare-cli");

    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn default_download_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| PathBuf::from("."))
}
