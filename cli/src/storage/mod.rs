use byteshare::crypto::credential::generate_credential;
use std::path::PathBuf;

pub struct Storage {
    pub id: u32,
    pub alias: String,
    pub http_port: u16,
    pub multicast_port: u16,
    pub cert_pem: String,
    pub key_pem: String,
    pub fingerprint: String,

    pub config_dir: PathBuf,
    pub download_dir: PathBuf,
}

impl Storage {
    pub fn load_credential(&mut self) -> anyhow::Result<()> {
        let cert_path = self.config_dir.join(format!("{}.cert.pem", self.id));
        let key_path = self.config_dir.join(format!("{}.key.pem", self.id));
        let fingerprint_path = self.config_dir.join(format!("{}.fingerprint", self.id));

        if cert_path.exists() && key_path.exists() {
            self.cert_pem = std::fs::read_to_string(&cert_path)?;
            self.key_pem = std::fs::read_to_string(&key_path)?;
            self.fingerprint = std::fs::read_to_string(&fingerprint_path)?;
            return Ok(());
        }

        let credential = generate_credential()?;
        self.cert_pem = credential.cert_pem;
        self.key_pem = credential.key_pem;
        self.fingerprint = credential.fingerprint;

        std::fs::write(cert_path, &self.cert_pem)?;
        std::fs::write(key_path, &self.key_pem)?;
        std::fs::write(fingerprint_path, &self.fingerprint)?;

        Ok(())
    }
}

impl Default for Storage {
    fn default() -> Self {
        let id = 999_999_999;
        let alias = default_alias();
        let http_port = 51117;
        let multicast_port = 51117;

        Self {
            id,
            alias,
            http_port,
            multicast_port,
            cert_pem: "".to_string(),
            key_pem: "".to_string(),
            fingerprint: "".to_string(),
            config_dir: default_config_dir(),
            download_dir: default_download_dir(),
        }
    }
}

fn default_alias() -> String {
    gethostname::gethostname().to_string_lossy().to_string()
}

fn default_config_dir() -> PathBuf {
    dirs::home_dir()
        .map(|home| home.join(".config"))
        .unwrap_or_else(|| PathBuf::from("./.config"))
        .join("byteshare-cli")
}

fn default_download_dir() -> PathBuf {
    dirs::download_dir().unwrap_or_else(|| PathBuf::from("."))
}
