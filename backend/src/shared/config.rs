#[derive(Debug, Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub redis_url: String,
    pub jwt_secret: String,
    pub require_auth: bool,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let require_auth = match std::env::var("REQUIRE_AUTH") {
            Ok(value) => parse_require_auth(Some(&value)),
            Err(std::env::VarError::NotPresent) => parse_require_auth(None),
            Err(std::env::VarError::NotUnicode(_)) => Err("REQUIRE_AUTH must be valid UTF-8"),
        }
        .expect("invalid REQUIRE_AUTH configuration");
        let jwt_secret = validate_jwt_secret(require_auth, std::env::var("JWT_SECRET").ok())
            .expect("invalid JWT_SECRET configuration");

        Self {
            database_url: std::env::var("DATABASE_URL")
                .unwrap_or_else(|_| "postgres://postgres:postgres@localhost:5432/quantumcart".to_string()),
            redis_url: std::env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1/".to_string()),
            jwt_secret,
            require_auth,
        }
    }
}

fn parse_require_auth(value: Option<&str>) -> Result<bool, &'static str> {
    match value {
        None | Some("false" | "0") => Ok(false),
        Some("true" | "1") => Ok(true),
        Some(_) => Err("REQUIRE_AUTH must be true, false, 1, or 0"),
    }
}

fn validate_jwt_secret(require_auth: bool, secret: Option<String>) -> Result<String, &'static str> {
    if !require_auth {
        return Ok(secret.unwrap_or_default());
    }
    let secret = secret.ok_or("JWT_SECRET is required in strict authentication mode")?;
    let trimmed = secret.trim();
    if trimmed.len() < 32
        || matches!(
            trimmed,
            "dev-secret-change-me-before-production"
                | "dev-secret-change-me"
                | "change-me-in-production"
                | "local-dev-secret"
                | "replace-me-with-a-strong-random-secret"
        )
    {
        return Err("JWT_SECRET must be a non-placeholder random secret of at least 32 bytes");
    }
    Ok(secret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_auth_flag_does_not_silently_accept_typos() {
        assert_eq!(parse_require_auth(None), Ok(false));
        assert_eq!(parse_require_auth(Some("false")), Ok(false));
        assert_eq!(parse_require_auth(Some("0")), Ok(false));
        assert_eq!(parse_require_auth(Some("true")), Ok(true));
        assert_eq!(parse_require_auth(Some("1")), Ok(true));
        for value in ["", "treu", "yes", "TRUE", " true "] {
            assert!(parse_require_auth(Some(value)).is_err());
        }
    }

    #[test]
    fn strict_mode_rejects_missing_weak_and_placeholder_secrets() {
        assert!(validate_jwt_secret(true, None).is_err());
        for value in [
            "",
            "short-secret",
            "                                ",
            "dev-secret-change-me-before-production",
            "replace-me-with-a-strong-random-secret",
            "  replace-me-with-a-strong-random-secret  ",
        ] {
            assert!(validate_jwt_secret(true, Some(value.to_string())).is_err());
        }
    }

    #[test]
    fn explicit_demo_mode_and_configured_strict_mode_are_preserved() {
        assert_eq!(validate_jwt_secret(false, None), Ok(String::new()));
        let value = "test-only-0123456789abcdefghijklmnop".to_string();
        assert_eq!(validate_jwt_secret(true, Some(value.clone())), Ok(value));
    }
}
