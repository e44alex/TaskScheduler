use std::{
    net::{
        IpAddr,
        Ipv4Addr,
        SocketAddr,
    },
    str::FromStr,
};

use anyhow::{
    Context,
    Result,
};

const DEFAULT_HTTP_HOST: IpAddr = IpAddr::V4(Ipv4Addr::UNSPECIFIED);
const DEFAULT_HTTP_PORT: u16 = 8080;
const DEFAULT_LOG_LEVEL: &str = "info";

/// Runtime configuration, validated at startup. No `Debug` impl: `database_url` holds credentials.
pub struct Config {
    pub http_addr: SocketAddr,
    pub database_url: String,
    pub log_level: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        Self::from_lookup(|key| std::env::var(key).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self> {
        let host = parse_or(&lookup, "FORGE_HTTP_HOST", DEFAULT_HTTP_HOST)?;
        let port = parse_or(&lookup, "FORGE_HTTP_PORT", DEFAULT_HTTP_PORT)?;
        let database_url = lookup("DATABASE_URL")
            .filter(|value| !value.trim().is_empty())
            .context("DATABASE_URL must be set")?;
        let log_level = lookup("FORGE_LOG_LEVEL").unwrap_or_else(|| DEFAULT_LOG_LEVEL.to_string());

        Ok(Self {
            http_addr: SocketAddr::new(host, port),
            database_url,
            log_level,
        })
    }
}

fn parse_or<T>(lookup: &impl Fn(&str) -> Option<String>, key: &str, default: T) -> Result<T>
where
    T: FromStr,
    T::Err: std::error::Error + Send + Sync + 'static,
{
    match lookup(key) {
        None => Ok(default),
        Some(raw) => raw
            .parse()
            .with_context(|| format!("{key} has invalid value {raw:?}")),
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const DB_URL: &str = "postgres://user:pass@localhost:5432/forge";

    fn load(vars: &[(&str, &str)]) -> Result<Config> {
        let vars: HashMap<String, String> = vars
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        Config::from_lookup(|key| vars.get(key).cloned())
    }

    fn load_err(vars: &[(&str, &str)]) -> String {
        load(vars)
            .err()
            .expect("config should be invalid")
            .to_string()
    }

    #[test]
    fn uses_defaults_when_only_database_url_is_set() {
        let config = load(&[("DATABASE_URL", DB_URL)]).expect("config should be valid");

        assert_eq!(
            config.http_addr,
            SocketAddr::new(DEFAULT_HTTP_HOST, DEFAULT_HTTP_PORT)
        );
        assert_eq!(config.database_url, DB_URL);
        assert_eq!(config.log_level, DEFAULT_LOG_LEVEL);
    }

    #[test]
    fn reads_overrides() {
        let config = load(&[
            ("DATABASE_URL", DB_URL),
            ("FORGE_HTTP_HOST", "127.0.0.1"),
            ("FORGE_HTTP_PORT", "9000"),
            ("FORGE_LOG_LEVEL", "debug"),
        ])
        .expect("config should be valid");

        assert_eq!(
            config.http_addr,
            "127.0.0.1:9000".parse().expect("valid addr")
        );
        assert_eq!(config.log_level, "debug");
    }

    #[test]
    fn rejects_missing_database_url() {
        assert!(load_err(&[]).contains("DATABASE_URL"));
    }

    #[test]
    fn rejects_blank_database_url() {
        assert!(load_err(&[("DATABASE_URL", "  ")]).contains("DATABASE_URL"));
    }

    #[test]
    fn rejects_invalid_port() {
        let error = load_err(&[("DATABASE_URL", DB_URL), ("FORGE_HTTP_PORT", "http")]);

        assert!(error.contains("FORGE_HTTP_PORT"));
    }

    #[test]
    fn rejects_invalid_host() {
        let error = load_err(&[("DATABASE_URL", DB_URL), ("FORGE_HTTP_HOST", "not-an-ip")]);

        assert!(error.contains("FORGE_HTTP_HOST"));
    }
}
