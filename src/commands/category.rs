use crate::client::ZaimClient;
use crate::error::Result;

use super::output_json;

pub fn list(client: &ZaimClient, default: bool) -> Result<()> {
    if default {
        let categories = client.default_categories()?;
        output_json(&categories)
    } else {
        let categories = client.categories()?;
        output_json(&categories)
    }
}
