use anyhow::{
    Context,
    Result,
    anyhow,
};
use tracing_subscriber::EnvFilter;

pub fn init_tracing(log_level: &str) -> Result<()> {
    let filter = EnvFilter::try_new(log_level)
        .with_context(|| format!("FORGE_LOG_LEVEL has invalid value {log_level:?}"))?;

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .try_init()
        .map_err(|error| anyhow!(error))
}
