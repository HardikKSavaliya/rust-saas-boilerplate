use serde::Deserialize;
use std::net::SocketAddr;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    #[serde(default = "default_host")]
    pub host: String,
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default = "default_environment")]
    pub environment: String,
    /// Required: there is deliberately no default, so credentials never live in source.
    pub database_url: String,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    3000
}

fn default_environment() -> String {
    "development".to_string()
}

impl AppConfig {
    /// Load configuration from environment variables (and a `.env` file if present).
    ///
    /// Returns an error naming the problem (e.g. a missing `DATABASE_URL`) instead of panicking.
    pub fn from_env() -> Result<Self, config::ConfigError> {
        dotenvy::dotenv().ok();

        // Use "__" separator so DATABASE_URL maps to database_url (not database.url)
        config::Config::builder()
            .add_source(config::Environment::default().separator("__"))
            .build()?
            .try_deserialize::<AppConfig>()
    }

    /// Resolve `HOST` and `PORT` to a socket address.
    ///
    /// Accepts IP literals (`0.0.0.0`, `127.0.0.1`) and hostnames (`localhost`),
    /// which `SocketAddr::parse` alone would reject.
    pub fn server_addr(&self) -> std::io::Result<SocketAddr> {
        use std::net::ToSocketAddrs;

        (self.host.as_str(), self.port)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| {
                std::io::Error::new(
                    std::io::ErrorKind::AddrNotAvailable,
                    format!("HOST {:?} did not resolve to any address", self.host),
                )
            })
    }

    /// The database URL with any password replaced by `***`, safe to log.
    pub fn redacted_database_url(&self) -> String {
        redact_url_password(&self.database_url)
    }

    pub fn is_production(&self) -> bool {
        self.environment.eq_ignore_ascii_case("production")
    }

    #[allow(dead_code)]
    pub fn is_development(&self) -> bool {
        self.environment.eq_ignore_ascii_case("development")
    }
}

/// Replace the password in a `scheme://user:password@host/...` URL with `***`.
/// Anything that doesn't look like that shape is returned unchanged.
fn redact_url_password(url: &str) -> String {
    let Some(scheme_end) = url.find("://") else {
        return url.to_string();
    };
    let authority_start = scheme_end + 3;
    let authority_end = url[authority_start..]
        .find('/')
        .map(|i| authority_start + i)
        .unwrap_or(url.len());
    let authority = &url[authority_start..authority_end];

    let Some(at) = authority.rfind('@') else {
        return url.to_string();
    };
    let userinfo = &authority[..at];
    let Some(colon) = userinfo.find(':') else {
        return url.to_string();
    };

    format!(
        "{}{}:***{}",
        &url[..authority_start],
        &userinfo[..colon],
        &url[authority_start + at..]
    )
}

#[cfg(test)]
mod tests {
    use super::{redact_url_password, AppConfig};

    fn config_with(host: &str, port: u16) -> AppConfig {
        AppConfig {
            host: host.to_string(),
            port,
            environment: "development".to_string(),
            database_url: String::new(),
        }
    }

    #[test]
    fn server_addr_accepts_ip_literal() {
        let addr = config_with("127.0.0.1", 3000).server_addr().unwrap();
        assert_eq!(addr.to_string(), "127.0.0.1:3000");
    }

    #[test]
    fn server_addr_accepts_hostname() {
        let addr = config_with("localhost", 3000).server_addr().unwrap();
        assert_eq!(addr.port(), 3000);
        assert!(addr.ip().is_loopback());
    }

    #[test]
    fn server_addr_rejects_unresolvable_host() {
        assert!(config_with("no-such-host.invalid", 3000)
            .server_addr()
            .is_err());
    }

    #[test]
    fn redacts_password() {
        assert_eq!(
            redact_url_password("postgres://postgres:secret@localhost:5432/saas"),
            "postgres://postgres:***@localhost:5432/saas"
        );
    }

    #[test]
    fn leaves_urls_without_password_alone() {
        assert_eq!(
            redact_url_password("postgres://localhost/saas"),
            "postgres://localhost/saas"
        );
        assert_eq!(
            redact_url_password("postgres://user@localhost/saas"),
            "postgres://user@localhost/saas"
        );
    }

    #[test]
    fn at_sign_in_path_is_not_mistaken_for_userinfo() {
        assert_eq!(
            redact_url_password("postgres://localhost/db?x=a@b"),
            "postgres://localhost/db?x=a@b"
        );
    }
}
