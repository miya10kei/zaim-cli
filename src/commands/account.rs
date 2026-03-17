use crate::client::ZaimClient;
use crate::error::Result;

use super::output_json;

pub fn list(client: &ZaimClient, default: bool) -> Result<()> {
    if default {
        let accounts = client.default_accounts()?;
        output_json(&accounts)
    } else {
        let accounts = client.accounts()?;
        output_json(&accounts)
    }
}
