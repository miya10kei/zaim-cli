pub mod account;
pub mod auth;
pub mod category;
pub mod currency;
pub mod genre;
pub mod money;
pub mod user;

use crate::error::Result;
use crate::models::{CliError, CliErrorDetail, CliOutput};
use serde::Serialize;

pub fn output_json<T: Serialize>(data: &T) -> Result<()> {
    let out = CliOutput {
        status: "success",
        data,
    };
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}

pub fn output_error(err: &crate::error::Error) {
    let out = CliError {
        status: "error",
        error: CliErrorDetail {
            code: err.code().to_string(),
            message: err.to_string(),
        },
    };
    if let Ok(json) = serde_json::to_string_pretty(&out) {
        eprintln!("{json}");
    } else {
        eprintln!("{err}");
    }
}
