pub mod env;
pub mod keychain;
pub mod pass;

use crate::error::Result;

/// Abstraction over different credential storage backends.
pub trait CredentialBackend {
    fn get(&self, key: &str) -> Result<String>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn delete(&self, key: &str) -> Result<()>;
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum BackendType {
    Pass,
    Keychain,
    Env,
}

pub fn create_backend(backend: BackendType) -> Box<dyn CredentialBackend> {
    match backend {
        BackendType::Pass => Box::new(pass::PassBackend::new()),
        BackendType::Keychain => Box::new(keychain::KeychainBackend),
        BackendType::Env => Box::new(env::EnvBackend),
    }
}

const PREFIX: &str = "zaim-cli";

pub struct Credentials {
    pub consumer_key: String,
    pub consumer_secret: String,
    pub access_token: String,
    pub access_token_secret: String,
}

impl Credentials {
    pub fn load(backend: &dyn CredentialBackend) -> Result<Self> {
        Ok(Self {
            consumer_key: backend.get(&format!("{PREFIX}/consumer_key"))?,
            consumer_secret: backend.get(&format!("{PREFIX}/consumer_secret"))?,
            access_token: backend.get(&format!("{PREFIX}/access_token"))?,
            access_token_secret: backend.get(&format!("{PREFIX}/access_token_secret"))?,
        })
    }

    pub fn save(&self, backend: &dyn CredentialBackend) -> Result<()> {
        backend.set(&format!("{PREFIX}/consumer_key"), &self.consumer_key)?;
        backend.set(&format!("{PREFIX}/consumer_secret"), &self.consumer_secret)?;
        backend.set(&format!("{PREFIX}/access_token"), &self.access_token)?;
        backend.set(
            &format!("{PREFIX}/access_token_secret"),
            &self.access_token_secret,
        )?;
        Ok(())
    }

    pub fn delete(backend: &dyn CredentialBackend) -> Result<()> {
        let _ = backend.delete(&format!("{PREFIX}/consumer_key"));
        let _ = backend.delete(&format!("{PREFIX}/consumer_secret"));
        let _ = backend.delete(&format!("{PREFIX}/access_token"));
        let _ = backend.delete(&format!("{PREFIX}/access_token_secret"));
        Ok(())
    }

    pub fn save_consumer(
        backend: &dyn CredentialBackend,
        consumer_key: &str,
        consumer_secret: &str,
    ) -> Result<()> {
        backend.set(&format!("{PREFIX}/consumer_key"), consumer_key)?;
        backend.set(&format!("{PREFIX}/consumer_secret"), consumer_secret)?;
        Ok(())
    }

    pub fn save_access_token(
        backend: &dyn CredentialBackend,
        access_token: &str,
        access_token_secret: &str,
    ) -> Result<()> {
        backend.set(&format!("{PREFIX}/access_token"), access_token)?;
        backend.set(
            &format!("{PREFIX}/access_token_secret"),
            access_token_secret,
        )?;
        Ok(())
    }
}
