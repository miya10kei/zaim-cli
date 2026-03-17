use std::process;

use clap::{Parser, Subcommand};

use zaim_cli::client::ZaimClient;
use zaim_cli::commands;
use zaim_cli::credential::{self, BackendType, CredentialBackend, Credentials};
use zaim_cli::error::Error;

#[derive(Debug, Parser)]
#[command(
    name = "zaim",
    version,
    about = "CLI tool for Zaim household budget app"
)]
struct Cli {
    /// Credential storage backend
    #[arg(long, value_enum, default_value_t = BackendType::Pass, global = true)]
    credential_backend: BackendType,

    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Authentication management
    Auth {
        #[command(subcommand)]
        command: commands::auth::AuthCommand,
    },
    /// User information
    User {
        #[command(subcommand)]
        command: UserCommand,
    },
    /// Money record operations
    Money {
        #[command(subcommand)]
        command: commands::money::MoneyCommand,
    },
    /// Category operations
    Category {
        #[command(subcommand)]
        command: CategoryCommand,
    },
    /// Genre operations
    Genre {
        #[command(subcommand)]
        command: GenreCommand,
    },
    /// Account operations
    Account {
        #[command(subcommand)]
        command: AccountCommand,
    },
    /// Currency operations
    Currency {
        #[command(subcommand)]
        command: CurrencyCommand,
    },
}

#[derive(Debug, Subcommand)]
enum UserCommand {
    /// Verify and show current user info
    Verify,
}

#[derive(Debug, Subcommand)]
enum CategoryCommand {
    /// List categories
    List {
        /// Show default categories instead of user categories
        #[arg(long)]
        default: bool,
    },
}

#[derive(Debug, Subcommand)]
enum GenreCommand {
    /// List genres
    List {
        /// Show default genres instead of user genres
        #[arg(long)]
        default: bool,
    },
}

#[derive(Debug, Subcommand)]
enum AccountCommand {
    /// List accounts
    List {
        /// Show default accounts instead of user accounts
        #[arg(long)]
        default: bool,
    },
}

#[derive(Debug, Subcommand)]
enum CurrencyCommand {
    /// List currencies
    List,
}

fn main() {
    let cli = Cli::parse();
    let backend = credential::create_backend(cli.credential_backend);

    let result = run(&cli.command, backend.as_ref());
    if let Err(e) = result {
        commands::output_error(&e);
        process::exit(e.exit_code());
    }
}

fn run(command: &Command, backend: &dyn CredentialBackend) -> zaim_cli::error::Result<()> {
    match command {
        Command::Auth { command } => commands::auth::run(command, backend),
        Command::User { command } => {
            let client = authenticated_client(backend)?;
            match command {
                UserCommand::Verify => commands::user::verify(&client),
            }
        }
        Command::Money { command } => {
            let client = authenticated_client(backend)?;
            commands::money::run(command, &client)
        }
        Command::Category { command } => {
            let client = authenticated_client(backend)?;
            match command {
                CategoryCommand::List { default } => commands::category::list(&client, *default),
            }
        }
        Command::Genre { command } => {
            let client = authenticated_client(backend)?;
            match command {
                GenreCommand::List { default } => commands::genre::list(&client, *default),
            }
        }
        Command::Account { command } => {
            let client = authenticated_client(backend)?;
            match command {
                AccountCommand::List { default } => commands::account::list(&client, *default),
            }
        }
        Command::Currency { command } => {
            let client = authenticated_client(backend)?;
            match command {
                CurrencyCommand::List => commands::currency::list(&client),
            }
        }
    }
}

fn authenticated_client(backend: &dyn CredentialBackend) -> zaim_cli::error::Result<ZaimClient> {
    let creds = Credentials::load(backend).map_err(|_| Error::AuthRequired)?;
    Ok(ZaimClient::new(&creds))
}
