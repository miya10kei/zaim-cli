use crate::error::{Error, Result};

use super::CredentialBackend;
use std::process::Command;

pub struct PassBackend {
    store_dir: Option<String>,
}

impl Default for PassBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl PassBackend {
    pub fn new() -> Self {
        Self { store_dir: None }
    }

    #[cfg(test)]
    pub fn with_store_dir(store_dir: String) -> Self {
        Self {
            store_dir: Some(store_dir),
        }
    }

    fn pass_command(&self) -> Command {
        let mut cmd = Command::new("pass");
        if let Some(dir) = &self.store_dir {
            cmd.env("PASSWORD_STORE_DIR", dir);
        }
        cmd
    }
}

impl CredentialBackend for PassBackend {
    fn get(&self, key: &str) -> Result<String> {
        let output = self
            .pass_command()
            .arg("show")
            .arg(key)
            .output()
            .map_err(|e| Error::Credential(format!("failed to run `pass show`: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Credential(format!(
                "`pass show {key}` failed: {stderr}"
            )));
        }

        let value = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if value.is_empty() {
            return Err(Error::Credential(format!("empty value for key: {key}")));
        }
        Ok(value)
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        let mut child = self
            .pass_command()
            .arg("insert")
            .arg("-m")
            .arg("-f")
            .arg(key)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .map_err(|e| Error::Credential(format!("failed to run `pass insert`: {e}")))?;

        use std::io::Write;
        if let Some(stdin) = child.stdin.as_mut() {
            stdin
                .write_all(value.as_bytes())
                .map_err(|e| Error::Credential(format!("failed to write to pass stdin: {e}")))?;
        }

        let output = child
            .wait_with_output()
            .map_err(|e| Error::Credential(format!("failed to wait for pass: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Credential(format!(
                "`pass insert {key}` failed: {stderr}"
            )));
        }
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<()> {
        let output = self
            .pass_command()
            .arg("rm")
            .arg("-f")
            .arg(key)
            .output()
            .map_err(|e| Error::Credential(format!("failed to run `pass rm`: {e}")))?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(Error::Credential(format!(
                "`pass rm {key}` failed: {stderr}"
            )));
        }
        Ok(())
    }
}
