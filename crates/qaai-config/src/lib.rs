use std::{
    env, fmt,
    net::{IpAddr, Ipv4Addr, SocketAddr},
    str::FromStr,
};

use anyhow::{Context, Result, anyhow};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct Settings {
    pub app_name: String,
    pub environment: AppEnvironment,
    pub log_filter: String,
    pub release_sha: String,
    pub cors_allow_origin: Option<String>,
    pub api: ApiSettings,
}

impl Settings {
    pub fn from_env() -> Result<Self> {
        let app_name = env::var("APP_NAME").unwrap_or_else(|_| "qaai-api".to_string());
        let environment = env::var("APP_ENV")
            .unwrap_or_else(|_| "development".to_string())
            .parse()
            .context("APP_ENV must be one of: development, staging, production")?;
        let log_filter = env::var("RUST_LOG").unwrap_or_else(|_| "info,qaai_api=debug".to_string());
        let release_sha = env::var("APP_RELEASE_SHA").unwrap_or_else(|_| "dev".to_string());
        let cors_allow_origin = optional_var("CORS_ALLOW_ORIGIN");
        let host = env::var("API_HOST")
            .unwrap_or_else(|_| Ipv4Addr::UNSPECIFIED.to_string())
            .parse()
            .context("API_HOST must be a valid IP address")?;
        let port = env::var("API_PORT")
            .unwrap_or_else(|_| "3000".to_string())
            .parse()
            .context("API_PORT must be a valid u16")?;

        Ok(Self {
            app_name,
            environment,
            log_filter,
            release_sha,
            cors_allow_origin,
            api: ApiSettings { host, port },
        })
    }
}

#[derive(Debug, Clone)]
pub struct ApiSettings {
    pub host: IpAddr,
    pub port: u16,
}

impl ApiSettings {
    pub fn bind_address(&self) -> SocketAddr {
        SocketAddr::from((self.host, self.port))
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AppEnvironment {
    Development,
    Staging,
    Production,
}

impl fmt::Display for AppEnvironment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let value = match self {
            Self::Development => "development",
            Self::Staging => "staging",
            Self::Production => "production",
        };

        f.write_str(value)
    }
}

impl FromStr for AppEnvironment {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim().to_ascii_lowercase().as_str() {
            "development" | "dev" => Ok(Self::Development),
            "staging" | "stage" => Ok(Self::Staging),
            "production" | "prod" => Ok(Self::Production),
            other => Err(anyhow!("unsupported environment: {other}")),
        }
    }
}

fn optional_var(key: &str) -> Option<String> {
    env::var(key).ok().filter(|value| !value.trim().is_empty())
}
