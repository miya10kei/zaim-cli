use crate::client::ZaimClient;
use crate::error::Result;

use super::output_json;

pub fn verify(client: &ZaimClient) -> Result<()> {
    let user = client.user_verify()?;
    output_json(&user)
}
