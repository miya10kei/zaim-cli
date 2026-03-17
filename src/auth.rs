use std::collections::HashMap;
use std::fmt::Display;
use std::io::{self, Write};

use oauth1_request::{Builder, Credentials, HmacSha1, ParameterList};

use crate::credential::{self, CredentialBackend};
use crate::error::{Error, Result};

const REQUEST_TOKEN_URL: &str = "https://api.zaim.net/v2/auth/request";
const AUTHORIZE_URL: &str = "https://auth.zaim.net/users/auth";
const ACCESS_TOKEN_URL: &str = "https://api.zaim.net/v2/auth/access";

pub fn login(
    backend: &dyn CredentialBackend,
    consumer_key: &str,
    consumer_secret: &str,
) -> Result<()> {
    let http = reqwest::blocking::Client::new();
    // Step 1: Get request token
    let auth = {
        let client = Credentials::new(consumer_key, consumer_secret);
        let mut builder: Builder<'_, _, _, &str> = Builder::new(client, HmacSha1::new());
        builder.callback("oob");
        builder.authorize("POST", REQUEST_TOKEN_URL, &())
    };
    let resp = http
        .post(REQUEST_TOKEN_URL)
        .header("Authorization", auth)
        .form(&[("oauth_callback", "oob")])
        .send()?;
    let body = resp.text()?;
    let request_params: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let request_token = request_params
        .get("oauth_token")
        .ok_or_else(|| Error::OAuth("missing oauth_token in request token response".into()))?;
    let request_token_secret = request_params.get("oauth_token_secret").ok_or_else(|| {
        Error::OAuth("missing oauth_token_secret in request token response".into())
    })?;

    // Step 2: Direct user to authorize
    let authorize_url = format!("{AUTHORIZE_URL}?oauth_token={request_token}");
    eprintln!("Open the following URL in your browser to authorize:");
    eprintln!("{authorize_url}");
    eprint!("Enter the verification code (PIN): ");
    io::stderr().flush()?;

    let mut verifier = String::new();
    io::stdin().read_line(&mut verifier)?;
    let verifier = verifier.trim();

    // Step 3: Exchange for access token
    let auth = {
        let token = oauth1_request::Token::from_parts(
            consumer_key,
            consumer_secret,
            request_token.as_str(),
            request_token_secret.as_str(),
        );
        let params = ParameterList::new(vec![("oauth_verifier", &verifier as &dyn Display)]);
        let builder = Builder::with_token(token.as_ref(), HmacSha1::new());
        builder.authorize("POST", ACCESS_TOKEN_URL, &params)
    };
    let resp = http
        .post(ACCESS_TOKEN_URL)
        .header("Authorization", auth)
        .form(&[("oauth_verifier", verifier)])
        .send()?;
    let body = resp.text()?;
    let access_params: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes())
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    let access_token = access_params
        .get("oauth_token")
        .ok_or_else(|| Error::OAuth("missing oauth_token in access token response".into()))?;
    let access_token_secret = access_params.get("oauth_token_secret").ok_or_else(|| {
        Error::OAuth("missing oauth_token_secret in access token response".into())
    })?;

    // Save all credentials
    credential::Credentials::save_consumer(backend, consumer_key, consumer_secret)?;
    credential::Credentials::save_access_token(backend, access_token, access_token_secret)?;

    eprintln!("Authentication successful!");
    Ok(())
}
