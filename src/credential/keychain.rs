use crate::error::{Error, Result};

use super::CredentialBackend;

pub struct KeychainBackend;

impl CredentialBackend for KeychainBackend {
    fn get(&self, _key: &str) -> Result<String> {
        Err(Error::Credential(
            "keychain backend is not yet implemented".to_string(),
        ))
    }

    fn set(&self, _key: &str, _value: &str) -> Result<()> {
        Err(Error::Credential(
            "keychain backend is not yet implemented".to_string(),
        ))
    }

    fn delete(&self, _key: &str) -> Result<()> {
        Err(Error::Credential(
            "keychain backend is not yet implemented".to_string(),
        ))
    }
}
