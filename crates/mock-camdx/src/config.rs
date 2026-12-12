//! Mock settings, from the environment (see `.env.example`).

use std::path::PathBuf;
use std::time::Duration;

/// Settings for the simulated CamDX and CamDigiKey.
#[derive(Clone)]
pub struct MockConfig {
    pub port: u16,
    /// Base URL browsers use; also the `id_token` issuer.
    pub public_url: String,
    /// Simulated ministry latency range, in milliseconds.
    pub latency_ms: (u64, u64),
    /// How long a "timeout" failure hangs before answering 504.
    pub timeout_hang: Duration,
    /// Expected `X-Road-Client` header.
    pub xroad_client: String,
    /// The one registered OAuth client.
    pub client_id: String,
    pub client_secret: Option<String>,
    pub allowed_redirects: Vec<String>,
    pub id_token_secret: String,
    /// `id_token` lifetime.
    pub id_token_ttl: Duration,
    /// Seed file; the embedded copy is used when `None`.
    pub seed_path: Option<PathBuf>,
}

impl std::fmt::Debug for MockConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockConfig")
            .field("port", &self.port)
            .field("public_url", &self.public_url)
            .field("latency_ms", &self.latency_ms)
            .field("timeout_hang", &self.timeout_hang)
            .field("client_id", &self.client_id)
            .field("allowed_redirects", &self.allowed_redirects)
            .finish_non_exhaustive()
    }
}

fn env(key: &str) -> Option<String> {
    std::env::var(key).ok().filter(|v| !v.trim().is_empty())
}

fn parse_range(raw: &str) -> Option<(u64, u64)> {
    let (lo, hi) = if let Some((lo, hi)) = raw.split_once('-') {
        (lo.trim().parse().ok()?, hi.trim().parse().ok()?)
    } else {
        let v = raw.trim().parse().ok()?;
        (v, v)
    };
    (lo <= hi).then_some((lo, hi))
}

impl MockConfig {
    /// Reads the environment. Fails fast with a clear message.
    pub fn from_env() -> Result<Self, String> {
        let port = env("MOCK_CAMDX_PORT")
            .map_or(Ok(3001), |p| p.parse::<u16>())
            .map_err(|_| "MOCK_CAMDX_PORT must be a port number".to_owned())?;
        let latency_ms = match env("MOCK_LATENCY_MS") {
            None => (300, 1200),
            Some(raw) => parse_range(&raw).ok_or("MOCK_LATENCY_MS must look like 300-1200 or 0")?,
        };
        let timeout_hang = env("MOCK_TIMEOUT_HANG_MS")
            .map_or(Ok(15_000), |v| v.parse::<u64>())
            .map_err(|_| "MOCK_TIMEOUT_HANG_MS must be milliseconds".to_owned())?;
        let id_token_secret = env("MOCK_IDTOKEN_SECRET")
            .ok_or("MOCK_IDTOKEN_SECRET is required (copy .env.example to .env)")?;
        if id_token_secret == "change-me" {
            tracing::warn!("MOCK_IDTOKEN_SECRET is the example value; fine for local demos only");
        }
        let public_url =
            env("MOCK_CAMDX_PUBLIC_URL").unwrap_or_else(|| format!("http://localhost:{port}"));
        let mut allowed_redirects =
            vec![env("CAMDIGIKEY_REDIRECT_URI").unwrap_or_else(|| {
                "http://localhost:3000/api/v1/auth/camdigikey/callback".to_owned()
            })];
        if let Some(extra) = env("MOCK_EXTRA_REDIRECTS") {
            allowed_redirects.extend(extra.split(',').map(|s| s.trim().to_owned()));
        }
        Ok(Self {
            port,
            public_url,
            latency_ms,
            timeout_hang: Duration::from_millis(timeout_hang),
            xroad_client: env("CAMDX_XROAD_CLIENT")
                .unwrap_or_else(|| camdx::XROAD_CLIENT_ID.to_owned()),
            client_id: env("CAMDIGIKEY_CLIENT_ID").unwrap_or_else(|| "scholarlink-dev".to_owned()),
            client_secret: env("CAMDIGIKEY_CLIENT_SECRET"),
            allowed_redirects,
            id_token_secret,
            id_token_ttl: Duration::from_secs(300),
            seed_path: env("SEED_PATH").map(PathBuf::from),
        })
    }

    /// Fast, deterministic settings for tests: no latency, short hang.
    pub fn for_tests() -> Self {
        Self {
            port: 0,
            public_url: "http://127.0.0.1".to_owned(),
            latency_ms: (0, 0),
            timeout_hang: Duration::from_millis(1500),
            xroad_client: camdx::XROAD_CLIENT_ID.to_owned(),
            client_id: "scholarlink-test".to_owned(),
            client_secret: None,
            allowed_redirects: vec!["http://127.0.0.1:9/callback".to_owned()],
            id_token_secret: "test-secret".to_owned(),
            id_token_ttl: Duration::from_secs(300),
            seed_path: None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn latency_ranges_parse() {
        assert_eq!(parse_range("300-1200"), Some((300, 1200)));
        assert_eq!(parse_range("0"), Some((0, 0)));
        assert_eq!(parse_range(" 5 - 9 "), Some((5, 9)));
        assert_eq!(parse_range("9-5"), None);
        assert_eq!(parse_range("fast"), None);
    }
}
