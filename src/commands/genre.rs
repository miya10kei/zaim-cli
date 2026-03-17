use crate::client::ZaimClient;
use crate::error::Result;

use super::output_json;

pub fn list(client: &ZaimClient, default: bool) -> Result<()> {
    if default {
        let genres = client.default_genres()?;
        output_json(&genres)
    } else {
        let genres = client.genres()?;
        output_json(&genres)
    }
}
