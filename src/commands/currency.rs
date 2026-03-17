use crate::client::ZaimClient;
use crate::error::Result;

use super::output_json;

pub fn list(client: &ZaimClient) -> Result<()> {
    let currencies = client.currencies()?;
    output_json(&currencies)
}
