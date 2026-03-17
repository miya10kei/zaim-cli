use serde::{Deserialize, Serialize};

// --- API Response wrappers ---

#[derive(Debug, Deserialize)]
pub struct MoneyListResponse {
    pub money: Vec<Money>,
}

#[derive(Debug, Deserialize)]
pub struct MoneyMutationResponse {
    pub money: Money,
}

#[derive(Debug, Deserialize)]
pub struct UserVerifyResponse {
    pub me: User,
}

#[derive(Debug, Deserialize)]
pub struct CategoryListResponse {
    pub categories: Vec<Category>,
}

#[derive(Debug, Deserialize)]
pub struct GenreListResponse {
    pub genres: Vec<Genre>,
}

#[derive(Debug, Deserialize)]
pub struct AccountListResponse {
    pub accounts: Vec<Account>,
}

#[derive(Debug, Deserialize)]
pub struct CurrencyListResponse {
    pub currencies: Vec<Currency>,
}

#[derive(Debug, Deserialize)]
pub struct DefaultCategoryListResponse {
    pub categories: Vec<DefaultCategory>,
}

#[derive(Debug, Deserialize)]
pub struct DefaultGenreListResponse {
    pub genres: Vec<DefaultGenre>,
}

#[derive(Debug, Deserialize)]
pub struct DefaultAccountListResponse {
    pub accounts: Vec<DefaultAccount>,
}

// --- Domain models ---

#[derive(Debug, Serialize, Deserialize)]
pub struct Money {
    pub id: i64,
    pub mode: String,
    #[serde(default)]
    pub category_id: i64,
    #[serde(default)]
    pub genre_id: i64,
    #[serde(default)]
    pub from_account_id: i64,
    #[serde(default)]
    pub to_account_id: i64,
    #[serde(default)]
    pub amount: i64,
    pub date: String,
    #[serde(default)]
    pub comment: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub place: String,
    #[serde(default)]
    pub active: i32,
    #[serde(default)]
    pub created: String,
    #[serde(default)]
    pub currency_code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct User {
    pub id: i64,
    pub login: String,
    pub name: String,
    #[serde(default)]
    pub input_count: i64,
    #[serde(default)]
    pub day_count: i64,
    #[serde(default)]
    pub repeat_count: i64,
    #[serde(default)]
    pub currency_code: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Category {
    pub id: i64,
    pub name: String,
    pub mode: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub active: i32,
    #[serde(default)]
    pub parent_category_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Genre {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub category_id: i64,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub active: i32,
    #[serde(default)]
    pub parent_genre_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Account {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub active: i32,
    #[serde(default)]
    pub modified: String,
    #[serde(default)]
    pub parent_account_id: i64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Currency {
    pub currency_code: String,
    pub name: String,
    pub rate: f64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DefaultCategory {
    pub id: i64,
    pub name: String,
    pub mode: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub active: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DefaultGenre {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub category_id: i64,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub active: i32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DefaultAccount {
    pub id: i64,
    pub name: String,
    #[serde(default)]
    pub sort: i32,
    #[serde(default)]
    pub active: i32,
}

// --- CLI output ---

#[derive(Debug, Serialize)]
pub struct CliOutput<T: Serialize> {
    pub status: &'static str,
    pub data: T,
}

#[derive(Debug, Serialize)]
pub struct CliError {
    pub status: &'static str,
    pub error: CliErrorDetail,
}

#[derive(Debug, Serialize)]
pub struct CliErrorDetail {
    pub code: String,
    pub message: String,
}
