use std::collections::HashMap;
use std::fmt::Display;

use oauth1_request::{Builder, HmacSha1, ParameterList, Token};

use crate::credential;
use crate::error::{Error, Result};
use crate::models::*;

const BASE_URL: &str = "https://api.zaim.net/v2";

pub struct ZaimClient {
    token: Token<String, String>,
    http: reqwest::blocking::Client,
}

impl ZaimClient {
    pub fn new(creds: &credential::Credentials) -> Self {
        let token = Token::from_parts(
            creds.consumer_key.clone(),
            creds.consumer_secret.clone(),
            creds.access_token.clone(),
            creds.access_token_secret.clone(),
        );
        Self {
            token,
            http: reqwest::blocking::Client::new(),
        }
    }

    fn build_auth(&self, method: &str, url: &str, params: &[(&str, &str)]) -> String {
        let builder = Builder::with_token(self.token.as_ref(), HmacSha1::new());
        let request = ParameterList::new(
            params
                .iter()
                .map(|(k, v)| (*k, v as &dyn Display))
                .collect::<Vec<_>>(),
        );
        builder.authorize(method, url, &request)
    }

    fn get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<T> {
        let url = format!("{BASE_URL}{path}");
        let auth = self.build_auth("GET", &url, params);
        let mut req = self.http.get(&url).header("Authorization", auth);
        if !params.is_empty() {
            req = req.query(params);
        }
        let resp = req.send()?;
        let status = resp.status();
        let body = resp.text()?;
        if !status.is_success() {
            return Err(Error::Api {
                message: format!("HTTP {status}: {body}"),
            });
        }
        serde_json::from_str(&body).map_err(Error::from)
    }

    fn post<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<T> {
        let url = format!("{BASE_URL}{path}");
        let auth = self.build_auth("POST", &url, params);
        let form: HashMap<&str, &str> = params.iter().copied().collect();
        let resp = self
            .http
            .post(&url)
            .header("Authorization", auth)
            .form(&form)
            .send()?;
        let status = resp.status();
        let body = resp.text()?;
        if !status.is_success() {
            return Err(Error::Api {
                message: format!("HTTP {status}: {body}"),
            });
        }
        serde_json::from_str(&body).map_err(Error::from)
    }

    fn put<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> Result<T> {
        let url = format!("{BASE_URL}{path}");
        let auth = self.build_auth("PUT", &url, params);
        let form: HashMap<&str, &str> = params.iter().copied().collect();
        let resp = self
            .http
            .put(&url)
            .header("Authorization", auth)
            .form(&form)
            .send()?;
        let status = resp.status();
        let body = resp.text()?;
        if !status.is_success() {
            return Err(Error::Api {
                message: format!("HTTP {status}: {body}"),
            });
        }
        serde_json::from_str(&body).map_err(Error::from)
    }

    fn delete_req(&self, path: &str) -> Result<()> {
        let url = format!("{BASE_URL}{path}");
        let auth = self.build_auth("DELETE", &url, &[]);
        let resp = self
            .http
            .delete(&url)
            .header("Authorization", auth)
            .send()?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text()?;
            return Err(Error::Api {
                message: format!("HTTP {status}: {body}"),
            });
        }
        Ok(())
    }

    // --- User ---

    pub fn user_verify(&self) -> Result<User> {
        let resp: UserVerifyResponse = self.get("/home/user/verify", &[])?;
        Ok(resp.me)
    }

    // --- Money ---

    pub fn money_list(&self, params: &[(&str, &str)]) -> Result<Vec<Money>> {
        let resp: MoneyListResponse = self.get("/home/money", params)?;
        Ok(resp.money)
    }

    pub fn create_payment(&self, params: &[(&str, &str)]) -> Result<Money> {
        let resp: MoneyMutationResponse = self.post("/home/money/payment", params)?;
        Ok(resp.money)
    }

    pub fn create_income(&self, params: &[(&str, &str)]) -> Result<Money> {
        let resp: MoneyMutationResponse = self.post("/home/money/income", params)?;
        Ok(resp.money)
    }

    pub fn create_transfer(&self, params: &[(&str, &str)]) -> Result<Money> {
        let resp: MoneyMutationResponse = self.post("/home/money/transfer", params)?;
        Ok(resp.money)
    }

    pub fn update_payment(&self, id: i64, params: &[(&str, &str)]) -> Result<Money> {
        let resp: MoneyMutationResponse = self.put(&format!("/home/money/payment/{id}"), params)?;
        Ok(resp.money)
    }

    pub fn update_income(&self, id: i64, params: &[(&str, &str)]) -> Result<Money> {
        let resp: MoneyMutationResponse = self.put(&format!("/home/money/income/{id}"), params)?;
        Ok(resp.money)
    }

    pub fn update_transfer(&self, id: i64, params: &[(&str, &str)]) -> Result<Money> {
        let resp: MoneyMutationResponse =
            self.put(&format!("/home/money/transfer/{id}"), params)?;
        Ok(resp.money)
    }

    pub fn delete_money(&self, id: i64, mode: &str) -> Result<()> {
        self.delete_req(&format!("/home/money/{mode}/{id}"))
    }

    // --- Categories ---

    pub fn categories(&self) -> Result<Vec<Category>> {
        let resp: CategoryListResponse = self.get("/home/category", &[])?;
        Ok(resp.categories)
    }

    pub fn default_categories(&self) -> Result<Vec<DefaultCategory>> {
        let resp: DefaultCategoryListResponse = self.get("/category", &[])?;
        Ok(resp.categories)
    }

    // --- Genres ---

    pub fn genres(&self) -> Result<Vec<Genre>> {
        let resp: GenreListResponse = self.get("/home/genre", &[])?;
        Ok(resp.genres)
    }

    pub fn default_genres(&self) -> Result<Vec<DefaultGenre>> {
        let resp: DefaultGenreListResponse = self.get("/genre", &[])?;
        Ok(resp.genres)
    }

    // --- Accounts ---

    pub fn accounts(&self) -> Result<Vec<Account>> {
        let resp: AccountListResponse = self.get("/home/account", &[])?;
        Ok(resp.accounts)
    }

    pub fn default_accounts(&self) -> Result<Vec<DefaultAccount>> {
        let resp: DefaultAccountListResponse = self.get("/account", &[])?;
        Ok(resp.accounts)
    }

    // --- Currencies ---

    pub fn currencies(&self) -> Result<Vec<Currency>> {
        let resp: CurrencyListResponse = self.get("/currency", &[])?;
        Ok(resp.currencies)
    }
}
