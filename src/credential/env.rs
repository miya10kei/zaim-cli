use crate::error::{Error, Result};

use super::CredentialBackend;

pub struct EnvBackend;

impl EnvBackend {
    fn env_key(key: &str) -> String {
        key.replace(['/', '-'], "_").to_uppercase()
    }
}

impl CredentialBackend for EnvBackend {
    fn get(&self, key: &str) -> Result<String> {
        let env_key = Self::env_key(key);
        std::env::var(&env_key)
            .map_err(|_| Error::Credential(format!("environment variable {env_key} is not set")))
    }

    fn set(&self, _key: &str, _value: &str) -> Result<()> {
        Err(Error::Credential(
            "env backend does not support writing. Set environment variables directly.".to_string(),
        ))
    }

    fn delete(&self, _key: &str) -> Result<()> {
        Err(Error::Credential(
            "env backend does not support deletion. Unset environment variables directly."
                .to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_env_key_conversion() {
        assert_eq!(
            EnvBackend::env_key("zaim-cli/consumer_key"),
            "ZAIM_CLI_CONSUMER_KEY"
        );
        assert_eq!(
            EnvBackend::env_key("zaim-cli/access_token_secret"),
            "ZAIM_CLI_ACCESS_TOKEN_SECRET"
        );
    }

    #[test]
    fn test_get_from_env() {
        unsafe {
            std::env::set_var("ZAIM_CLI_TEST_KEY", "test_value");
        }
        let backend = EnvBackend;
        let result = backend.get("zaim-cli/test_key");
        assert!(result.is_ok());
        assert_eq!(result.unwrap(), "test_value");
        unsafe {
            std::env::remove_var("ZAIM_CLI_TEST_KEY");
        }
    }

    #[test]
    fn test_get_missing_env() {
        let backend = EnvBackend;
        let result = backend.get("zaim-cli/nonexistent_key");
        assert!(result.is_err());
    }
}
