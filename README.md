# zaim-cli

CLI tool for [Zaim](https://zaim.net/) household budget app. Designed for use by AI agents with structured JSON output.

## Installation

Download the latest binary from [Releases](https://github.com/miya10kei/zaim-cli/releases), or build from source:

```bash
cargo install --path .
```

## Setup

1. Register an application at [Zaim Developers Center](https://dev.zaim.net/) to get your Consumer Key and Consumer Secret.

2. Authenticate:

```bash
zaim auth login --consumer-key YOUR_KEY --consumer-secret YOUR_SECRET
```

This will open an OAuth authorization flow. Credentials are stored via the `pass` password manager by default.

## Usage

```bash
# Check auth status
zaim auth status

# List money records
zaim money list
zaim money list --start-date 2024-01-01 --end-date 2024-01-31

# Create a payment
zaim money create payment --category-id 101 --genre-id 201 --amount 1500

# Create income
zaim money create income --category-id 11 --amount 300000

# Create transfer
zaim money create transfer --amount 50000 --from-account-id 1 --to-account-id 2

# Update a record
zaim money update payment 12345 --amount 2000

# Delete a record
zaim money delete 12345 --type payment

# List categories / genres / accounts / currencies
zaim category list
zaim category list --default
zaim genre list
zaim account list
zaim currency list

# User info
zaim user verify
```

## Credential Backends

Select with `--credential-backend`:

| Backend | Description | Status |
|---------|-------------|--------|
| `pass` | Linux `pass` password manager (default) | Implemented |
| `keychain` | macOS Keychain | Planned |
| `env` | Environment variables (`ZAIM_CLI_CONSUMER_KEY`, etc.) | Implemented (read-only) |

## Output

Default output is JSON (for AI agent consumption):

```json
{
  "status": "success",
  "data": [...]
}
```

Exit codes: `0` success, `1` general error, `2` auth error.

## Development

```bash
cargo fmt --check    # Check formatting
cargo clippy         # Lint
cargo test           # Run tests
```
