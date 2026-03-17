use clap::Subcommand;

use crate::client::ZaimClient;
use crate::error::Result;

use super::output_json;

#[derive(Debug, Subcommand)]
pub enum MoneyCommand {
    /// List money records
    List {
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        category_id: Option<i64>,
        #[arg(long)]
        genre_id: Option<i64>,
        /// Filter by type: payment, income, transfer
        #[arg(long, name = "type")]
        money_type: Option<String>,
        /// Sort order: date or id
        #[arg(long)]
        order: Option<String>,
        #[arg(long)]
        page: Option<i64>,
        #[arg(long)]
        limit: Option<i64>,
    },
    /// Create a new record
    Create {
        #[command(subcommand)]
        kind: CreateCommand,
    },
    /// Update an existing record
    Update {
        #[command(subcommand)]
        kind: UpdateCommand,
    },
    /// Delete a money record
    Delete {
        /// Record ID
        id: i64,
        /// Record type: payment, income, or transfer
        #[arg(long, name = "type")]
        money_type: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum CreateCommand {
    /// Create a payment (expense)
    Payment {
        #[arg(long)]
        category_id: i64,
        #[arg(long)]
        genre_id: i64,
        #[arg(long)]
        amount: i64,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        from_account_id: Option<i64>,
        #[arg(long)]
        comment: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        place: Option<String>,
    },
    /// Create an income record
    Income {
        #[arg(long)]
        category_id: i64,
        #[arg(long)]
        amount: i64,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        to_account_id: Option<i64>,
        #[arg(long)]
        comment: Option<String>,
        #[arg(long)]
        place: Option<String>,
    },
    /// Create a transfer between accounts
    Transfer {
        #[arg(long)]
        amount: i64,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        from_account_id: Option<i64>,
        #[arg(long)]
        to_account_id: Option<i64>,
        #[arg(long)]
        comment: Option<String>,
    },
}

#[derive(Debug, Subcommand)]
pub enum UpdateCommand {
    /// Update a payment record
    Payment {
        /// Record ID
        id: i64,
        #[arg(long)]
        category_id: Option<i64>,
        #[arg(long)]
        genre_id: Option<i64>,
        #[arg(long)]
        amount: Option<i64>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        from_account_id: Option<i64>,
        #[arg(long)]
        comment: Option<String>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        place: Option<String>,
    },
    /// Update an income record
    Income {
        /// Record ID
        id: i64,
        #[arg(long)]
        category_id: Option<i64>,
        #[arg(long)]
        amount: Option<i64>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        to_account_id: Option<i64>,
        #[arg(long)]
        comment: Option<String>,
        #[arg(long)]
        place: Option<String>,
    },
    /// Update a transfer record
    Transfer {
        /// Record ID
        id: i64,
        #[arg(long)]
        amount: Option<i64>,
        #[arg(long)]
        date: Option<String>,
        #[arg(long)]
        from_account_id: Option<i64>,
        #[arg(long)]
        to_account_id: Option<i64>,
        #[arg(long)]
        comment: Option<String>,
    },
}

pub fn run(cmd: &MoneyCommand, client: &ZaimClient) -> Result<()> {
    match cmd {
        MoneyCommand::List {
            start_date,
            end_date,
            category_id,
            genre_id,
            money_type,
            order,
            page,
            limit,
        } => {
            let mut params: Vec<(&str, String)> = Vec::new();
            if let Some(v) = start_date {
                params.push(("start_date", v.clone()));
            }
            if let Some(v) = end_date {
                params.push(("end_date", v.clone()));
            }
            if let Some(v) = category_id {
                params.push(("category_id", v.to_string()));
            }
            if let Some(v) = genre_id {
                params.push(("genre_id", v.to_string()));
            }
            if let Some(v) = money_type {
                params.push(("mode", v.clone()));
            }
            if let Some(v) = order {
                params.push(("order", v.clone()));
            }
            if let Some(v) = page {
                params.push(("page", v.to_string()));
            }
            if let Some(v) = limit {
                params.push(("limit", v.to_string()));
            }
            let params_ref: Vec<(&str, &str)> =
                params.iter().map(|(k, v)| (*k, v.as_str())).collect();
            let records = client.money_list(&params_ref)?;
            output_json(&records)
        }
        MoneyCommand::Create { kind } => match kind {
            CreateCommand::Payment {
                category_id,
                genre_id,
                amount,
                date,
                from_account_id,
                comment,
                name,
                place,
            } => {
                let cat = category_id.to_string();
                let genre = genre_id.to_string();
                let amt = amount.to_string();
                let mut params: Vec<(&str, &str)> = vec![
                    ("category_id", &cat),
                    ("genre_id", &genre),
                    ("amount", &amt),
                ];
                let date_default = today();
                let date_str = date.as_deref().unwrap_or(&date_default);
                params.push(("date", date_str));
                let from_str;
                if let Some(v) = from_account_id {
                    from_str = v.to_string();
                    params.push(("from_account_id", &from_str));
                }
                if let Some(v) = comment.as_deref() {
                    params.push(("comment", v));
                }
                if let Some(v) = name.as_deref() {
                    params.push(("name", v));
                }
                if let Some(v) = place.as_deref() {
                    params.push(("place", v));
                }
                let record = client.create_payment(&params)?;
                output_json(&record)
            }
            CreateCommand::Income {
                category_id,
                amount,
                date,
                to_account_id,
                comment,
                place,
            } => {
                let cat = category_id.to_string();
                let amt = amount.to_string();
                let mut params: Vec<(&str, &str)> = vec![("category_id", &cat), ("amount", &amt)];
                let date_default = today();
                let date_str = date.as_deref().unwrap_or(&date_default);
                params.push(("date", date_str));
                let to_str;
                if let Some(v) = to_account_id {
                    to_str = v.to_string();
                    params.push(("to_account_id", &to_str));
                }
                if let Some(v) = comment.as_deref() {
                    params.push(("comment", v));
                }
                if let Some(v) = place.as_deref() {
                    params.push(("place", v));
                }
                let record = client.create_income(&params)?;
                output_json(&record)
            }
            CreateCommand::Transfer {
                amount,
                date,
                from_account_id,
                to_account_id,
                comment,
            } => {
                let amt = amount.to_string();
                let mut params: Vec<(&str, &str)> = vec![("amount", &amt)];
                let date_default = today();
                let date_str = date.as_deref().unwrap_or(&date_default);
                params.push(("date", date_str));
                let from_str;
                if let Some(v) = from_account_id {
                    from_str = v.to_string();
                    params.push(("from_account_id", &from_str));
                }
                let to_str;
                if let Some(v) = to_account_id {
                    to_str = v.to_string();
                    params.push(("to_account_id", &to_str));
                }
                if let Some(v) = comment.as_deref() {
                    params.push(("comment", v));
                }
                let record = client.create_transfer(&params)?;
                output_json(&record)
            }
        },
        MoneyCommand::Update { kind } => match kind {
            UpdateCommand::Payment {
                id,
                category_id,
                genre_id,
                amount,
                date,
                from_account_id,
                comment,
                name,
                place,
            } => {
                let mut owned: Vec<(String, String)> = Vec::new();
                if let Some(v) = category_id {
                    owned.push(("category_id".into(), v.to_string()));
                }
                if let Some(v) = genre_id {
                    owned.push(("genre_id".into(), v.to_string()));
                }
                if let Some(v) = amount {
                    owned.push(("amount".into(), v.to_string()));
                }
                if let Some(v) = date {
                    owned.push(("date".into(), v.clone()));
                }
                if let Some(v) = from_account_id {
                    owned.push(("from_account_id".into(), v.to_string()));
                }
                if let Some(v) = comment {
                    owned.push(("comment".into(), v.clone()));
                }
                if let Some(v) = name {
                    owned.push(("name".into(), v.clone()));
                }
                if let Some(v) = place {
                    owned.push(("place".into(), v.clone()));
                }
                let params: Vec<(&str, &str)> = owned
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                let record = client.update_payment(*id, &params)?;
                output_json(&record)
            }
            UpdateCommand::Income {
                id,
                category_id,
                amount,
                date,
                to_account_id,
                comment,
                place,
            } => {
                let mut owned: Vec<(String, String)> = Vec::new();
                if let Some(v) = category_id {
                    owned.push(("category_id".into(), v.to_string()));
                }
                if let Some(v) = amount {
                    owned.push(("amount".into(), v.to_string()));
                }
                if let Some(v) = date {
                    owned.push(("date".into(), v.clone()));
                }
                if let Some(v) = to_account_id {
                    owned.push(("to_account_id".into(), v.to_string()));
                }
                if let Some(v) = comment {
                    owned.push(("comment".into(), v.clone()));
                }
                if let Some(v) = place {
                    owned.push(("place".into(), v.clone()));
                }
                let params: Vec<(&str, &str)> = owned
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                let record = client.update_income(*id, &params)?;
                output_json(&record)
            }
            UpdateCommand::Transfer {
                id,
                amount,
                date,
                from_account_id,
                to_account_id,
                comment,
            } => {
                let mut owned: Vec<(String, String)> = Vec::new();
                if let Some(v) = amount {
                    owned.push(("amount".into(), v.to_string()));
                }
                if let Some(v) = date {
                    owned.push(("date".into(), v.clone()));
                }
                if let Some(v) = from_account_id {
                    owned.push(("from_account_id".into(), v.to_string()));
                }
                if let Some(v) = to_account_id {
                    owned.push(("to_account_id".into(), v.to_string()));
                }
                if let Some(v) = comment {
                    owned.push(("comment".into(), v.clone()));
                }
                let params: Vec<(&str, &str)> = owned
                    .iter()
                    .map(|(k, v)| (k.as_str(), v.as_str()))
                    .collect();
                let record = client.update_transfer(*id, &params)?;
                output_json(&record)
            }
        },
        MoneyCommand::Delete { id, money_type } => {
            client.delete_money(*id, money_type)?;
            output_json(&serde_json::json!({"deleted": true, "id": id}))
        }
    }
}

fn today() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}
