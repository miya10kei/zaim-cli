use clap::Subcommand;

use crate::client::ZaimClient;
use crate::credential::{CredentialBackend, Credentials};
use crate::error::Result;

use super::output_json;

#[derive(Debug, Subcommand)]
pub enum AuthCommand {
    /// Run OAuth login flow to authenticate with Zaim
    Login {
        /// Consumer key (will be saved to credential backend)
        #[arg(long)]
        consumer_key: String,
        /// Consumer secret (will be saved to credential backend)
        #[arg(long)]
        consumer_secret: String,
    },
    /// Check current authentication status
    Status,
    /// Remove stored credentials
    Logout,
}

pub fn run(cmd: &AuthCommand, backend: &dyn CredentialBackend) -> Result<()> {
    match cmd {
        AuthCommand::Login {
            consumer_key,
            consumer_secret,
        } => {
            crate::auth::login(backend, consumer_key, consumer_secret)?;
            output_json(&serde_json::json!({"authenticated": true}))
        }
        AuthCommand::Status => {
            let creds = Credentials::load(backend);
            match creds {
                Ok(creds) => {
                    let client = ZaimClient::new(&creds);
                    match client.user_verify() {
                        Ok(user) => output_json(&serde_json::json!({
                            "authenticated": true,
                            "user": user,
                        })),
                        Err(e) => output_json(&serde_json::json!({
                            "authenticated": false,
                            "error": e.to_string(),
                        })),
                    }
                }
                Err(_) => output_json(&serde_json::json!({
                    "authenticated": false,
                    "error": "No credentials found",
                })),
            }
        }
        AuthCommand::Logout => {
            Credentials::delete(backend)?;
            output_json(&serde_json::json!({"authenticated": false}))
        }
    }
}
