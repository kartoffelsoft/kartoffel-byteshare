use std::fs::OpenOptions;
use std::path::PathBuf;

pub fn new(log: Option<&str>) -> anyhow::Result<()> {
    let dir = dirs::home_dir()
        .map(|home| home.join(".config"))
        .unwrap_or_else(|| PathBuf::from("./.config"))
        .join("byteshare-cli");

    std::fs::create_dir_all(&dir)?;

    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(dir.join(log.unwrap_or("byteshare-cli.log")))?;

    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(
            "byteshare_cli=trace,byteshare=trace",
        ))
        .with_writer(file)
        .with_ansi(false)
        .with_target(true)
        .with_timer(tracing_subscriber::fmt::time::ChronoLocal::new(
            "%Y-%m-%dT%H:%M:%S%.3f".to_string(),
        ))
        .try_init()
        .map_err(|err| anyhow::anyhow!("failed to initialize log: {err:#}"))?;

    Ok(())
}
