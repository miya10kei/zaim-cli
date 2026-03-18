# zaim-cli

[Zaim](https://zaim.net/) 家計簿アプリ用のCLIツールです。AIエージェントからの利用を想定し、構造化されたJSON出力を提供します。

## インストール

[Releases](https://github.com/miya10kei/zaim-cli/releases) から最新のバイナリをダウンロードするか、ソースからビルドしてください:

```bash
cargo install --path .
```

## セットアップ

1. [Zaim Developers Center](https://dev.zaim.net/) でアプリケーションを登録し、Consumer Key と Consumer Secret を取得します。

2. 認証を実行します:

```bash
zaim auth login --consumer-key YOUR_KEY --consumer-secret YOUR_SECRET
```

OAuth認可フローが開始されます。認証情報はデフォルトで `pass` パスワードマネージャに保存されます。

## 使い方

### 認証

```bash
# 認証状態の確認
zaim auth status

# ログアウト（認証情報の削除）
zaim auth logout
```

### 収支の管理

```bash
# 一覧取得
zaim money list
zaim money list --start-date 2024-01-01 --end-date 2024-01-31
zaim money list --type payment --limit 20

# 支出の登録
zaim money create payment --category-id 101 --genre-id 201 --amount 1500

# 収入の登録
zaim money create income --category-id 11 --amount 300000

# 振替の登録
zaim money create transfer --amount 50000 --from-account-id 1 --to-account-id 2

# 更新
zaim money update payment 12345 --amount 2000

# 削除
zaim money delete 12345 --type payment
```

### マスタデータの取得

```bash
# カテゴリ一覧（ユーザー / デフォルト）
zaim category list
zaim category list --default

# ジャンル一覧
zaim genre list

# 口座一覧
zaim account list

# 通貨一覧
zaim currency list
```

### ユーザー情報

```bash
zaim user verify
```

## 認証情報バックエンド

`--credential-backend` オプションで選択できます:

| バックエンド | 説明 | 状態 |
|-------------|------|------|
| `pass` | Linux `pass` パスワードマネージャ（デフォルト） | 実装済み |
| `keychain` | macOS キーチェーン | 未実装 |
| `env` | 環境変数（`ZAIM_CLI_CONSUMER_KEY` 等） | 実装済み（読み取り専用） |

### 環境変数バックエンド

`--credential-backend env` を指定した場合、以下の環境変数が必要です:

| 環境変数 | 説明 |
|---------|------|
| `ZAIM_CLI_CONSUMER_KEY` | Consumer Key |
| `ZAIM_CLI_CONSUMER_SECRET` | Consumer Secret |
| `ZAIM_CLI_ACCESS_TOKEN` | Access Token |
| `ZAIM_CLI_ACCESS_TOKEN_SECRET` | Access Token Secret |

## 出力形式

すべてのコマンドはJSON形式で出力します:

```json
{
  "status": "success",
  "data": [...]
}
```

エラー時:

```json
{
  "status": "error",
  "error": {
    "code": "AUTH_REQUIRED",
    "message": "Authentication required. Run `zaim auth login` first."
  }
}
```

### 終了コード

| コード | 意味 |
|--------|------|
| `0` | 成功 |
| `1` | 一般エラー（HTTP、JSON、API、IO） |
| `2` | 認証エラー |

## 開発

```bash
cargo fmt --check    # フォーマットチェック
cargo clippy         # リント
cargo test           # テスト実行
```
