# zaim-cli 実装プラン

## 概要
Zaim（家計簿アプリ）の全APIをサポートするRust製CLIツール。
AIエージェントからの利用を主目的とし、JSON出力・スクリプタブルなインターフェースを提供する。

---

## 1. プロジェクト構成

```
zaim-cli/
├── Cargo.toml
├── Cargo.lock
├── rustfmt.toml
├── clippy.toml
├── .github/
│   └── workflows/
│       ├── ci.yml          # lint, format check, test
│       └── release.yml     # GitHub Release トリガーでクロスプラットフォームビルド & アセット添付
├── src/
│   ├── main.rs             # エントリポイント、clap CLI定義
│   ├── lib.rs              # ライブラリルート
│   ├── client.rs           # Zaim APIクライアント（OAuth1.0a署名、HTTPリクエスト）
│   ├── auth.rs             # OAuth認可フロー（リクエストトークン→認可→アクセストークン取得）
│   ├── credential/
│   │   ├── mod.rs          # CredentialBackend trait定義
│   │   ├── pass.rs         # Linux `pass` バックエンド
│   │   ├── keychain.rs     # macOS Keychain バックエンド（将来）stub実装
│   │   └── env.rs          # 環境変数バックエンド（将来）stub実装
│   ├── commands/
│   │   ├── mod.rs
│   │   ├── auth.rs         # zaim auth login / zaim auth status
│   │   ├── money.rs        # zaim money list / create / update / delete
│   │   ├── category.rs     # zaim category list
│   │   ├── genre.rs        # zaim genre list
│   │   ├── account.rs      # zaim account list
│   │   ├── currency.rs     # zaim currency list
│   │   └── user.rs         # zaim user verify
│   ├── models.rs           # APIレスポンス/リクエストの型定義
│   └── error.rs            # エラー型定義（thiserror）
├── tests/
│   └── integration/        # 統合テスト（モック使用）
│       └── mod.rs
└── README.md
```

---

## 2. 主要依存クレート

| クレート | 用途 |
|---------|------|
| `clap` (derive) | CLI引数パース |
| `reqwest` (blocking) | HTTPクライアント |
| `oauth1-request` | OAuth 1.0a 署名生成 |
| `serde` / `serde_json` | JSON シリアライズ/デシリアライズ |
| `thiserror` | エラー型 |
| `tokio` | 非同期ランタイム（reqwest async使用時） |
| `chrono` | 日付処理 |
| `tabled` | テーブル出力（human-readable） |

テスト用:
| `wiremock` | HTTPモックサーバー |
| `assert_cmd` | CLIインテグレーションテスト |

---

## 3. クレデンシャル管理

### CredentialBackend trait

```rust
pub trait CredentialBackend {
    fn get(&self, key: &str) -> Result<String>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    fn delete(&self, key: &str) -> Result<()>;
}
```

### 保存するキー（passのパス例: `zaim-cli/consumer_key`）
- `zaim-cli/consumer_key`
- `zaim-cli/consumer_secret`
- `zaim-cli/access_token`
- `zaim-cli/access_token_secret`

### バックエンド選択
- CLI引数 `--credential-backend` またはconfig/環境変数で選択
- デフォルト: `pass`
- 将来対応: `keychain`, `env`

### `pass` バックエンド実装
- `pass show <key>` で取得
- `pass insert -m <key>` で保存
- `pass rm -f <key>` で削除
- `std::process::Command` で呼び出し

---

## 4. Zaim API 対応一覧

### 認証 (OAuth 1.0a)
| コマンド | API | 説明 |
|---------|-----|------|
| `zaim auth login` | `POST /v2/auth/request` → 認可URL → `POST /v2/auth/access` | OAuth認可フロー実行 |
| `zaim auth status` | `GET /v2/home/user/verify` | 認証状態確認 |
| `zaim auth logout` | ローカルのみ | クレデンシャル削除 |

### ユーザー
| コマンド | API | 説明 |
|---------|-----|------|
| `zaim user verify` | `GET /v2/home/user/verify` | ユーザー情報取得 |

### 入出金記録 (Money)
| コマンド | API | 説明 |
|---------|-----|------|
| `zaim money list` | `GET /v2/home/money` | 記録一覧取得（フィルタ・ページネーション対応） |
| `zaim money create payment` | `POST /v2/home/money/payment` | 支出登録 |
| `zaim money create income` | `POST /v2/home/money/income` | 収入登録 |
| `zaim money create transfer` | `POST /v2/home/money/transfer` | 振替登録 |
| `zaim money update payment <id>` | `PUT /v2/home/money/payment/<id>` | 支出更新 |
| `zaim money update income <id>` | `PUT /v2/home/money/income/<id>` | 収入更新 |
| `zaim money update transfer <id>` | `PUT /v2/home/money/transfer/<id>` | 振替更新 |
| `zaim money delete <id>` | `DELETE /v2/home/money/<id>` | 記録削除 |

### マスターデータ
| コマンド | API | 説明 |
|---------|-----|------|
| `zaim category list` | `GET /v2/home/category` | ユーザーカテゴリ一覧 |
| `zaim category list --default` | `GET /v2/category` | デフォルトカテゴリ一覧 |
| `zaim genre list` | `GET /v2/home/genre` | ユーザージャンル一覧 |
| `zaim genre list --default` | `GET /v2/genre` | デフォルトジャンル一覧 |
| `zaim account list` | `GET /v2/home/account` | ユーザー口座一覧 |
| `zaim account list --default` | `GET /v2/account` | デフォルト口座一覧 |
| `zaim currency list` | `GET /v2/currency` | 通貨一覧 |

### 共通オプション
- `--output json|table` (デフォルト: `json` ← AIエージェント向け)
- `--credential-backend pass|keychain|env`

### `money list` フィルタオプション
- `--start-date YYYY-MM-DD`
- `--end-date YYYY-MM-DD`
- `--category-id <id>`
- `--genre-id <id>`
- `--type payment|income|transfer`
- `--order date|id`
- `--page <n>`
- `--limit <n>`

### `money create payment` パラメータ
- `--category-id` (必須)
- `--genre-id` (必須)
- `--amount` (必須)
- `--date YYYY-MM-DD` (デフォルト: 今日)
- `--from-account-id`
- `--comment`
- `--name` (店名)
- `--place`

### `money create income` パラメータ
- `--category-id` (必須)
- `--amount` (必須)
- `--date YYYY-MM-DD`
- `--to-account-id`
- `--comment`
- `--place`

### `money create transfer` パラメータ
- `--amount` (必須)
- `--date YYYY-MM-DD`
- `--from-account-id`
- `--to-account-id`
- `--comment`

---

## 5. 出力フォーマット

### JSON出力（デフォルト、AIエージェント向け）
```json
{
  "status": "success",
  "data": [ ... ]
}
```

エラー時:
```json
{
  "status": "error",
  "error": {
    "code": "AUTH_REQUIRED",
    "message": "Not authenticated. Run `zaim auth login` first."
  }
}
```

### テーブル出力（人間向け）
`--output table` で `tabled` クレートによるテーブル表示。

### 終了コード
- `0`: 成功
- `1`: 一般エラー
- `2`: 認証エラー

---

## 6. 実装ステップ

### Phase 1: プロジェクト基盤
1. `cargo init` でプロジェクト作成
2. `Cargo.toml` に依存クレート追加
3. `rustfmt.toml` / `clippy.toml` 設定
4. `.github/workflows/ci.yml` 作成（`cargo fmt --check`, `cargo clippy`, `cargo test`）
5. `.github/workflows/release.yml` 作成（GitHub Release トリガー、クロスプラットフォームビルド）
6. エラー型定義 (`error.rs`)
7. モデル型定義 (`models.rs`)

### Phase 2: クレデンシャル管理
8. `CredentialBackend` trait 定義
9. `pass` バックエンド実装
10. `keychain` / `env` バックエンドのstub実装
11. ユニットテスト

### Phase 3: APIクライアント
12. OAuth 1.0a 署名付きHTTPクライアント実装 (`client.rs`)
13. OAuth認可フロー実装 (`auth.rs`)
14. ユニットテスト（モック使用）

### Phase 4: CLIコマンド実装
15. `clap` によるCLI構造定義 (`main.rs`)
16. `auth` サブコマンド（login/status/logout）
17. `user` サブコマンド（verify）
18. `money` サブコマンド（list/create/update/delete）
19. `category` / `genre` / `account` / `currency` サブコマンド
20. 出力フォーマッター（JSON/table）

### Phase 5: テスト・品質
21. 統合テスト
22. CI/CDワークフロー動作確認
23. README.md 整備

---

## 7. CI/CD

### CI (`ci.yml`)
- トリガー: push (main), PR
- マトリクス: `ubuntu-latest`, `macos-latest`, `windows-latest`
- ステップ: `cargo fmt --check` → `cargo clippy -- -D warnings` → `cargo test`

### CD (`release.yml`)
- トリガー: GitHub Release 作成時
- クロスプラットフォームビルド:
  - `x86_64-unknown-linux-gnu`
  - `x86_64-unknown-linux-musl`
  - `aarch64-unknown-linux-gnu`
  - `x86_64-apple-darwin`
  - `aarch64-apple-darwin`
  - `x86_64-pc-windows-msvc`
- `cross` クレートまたは `cross-rs/cross` action を使用
- ビルド成果物をRelease assetsに添付
- バイナリ名: `zaim-cli-<target>.tar.gz` (Linux/macOS), `zaim-cli-<target>.zip` (Windows)

---

## 8. クロスプラットフォーム考慮

- `pass` バックエンドはLinux/macOS向け（GPG+passが必要）
- `keychain` バックエンドは将来macOS向け
- `env` バックエンドは全プラットフォーム対応
- Windows向けには `env` バックエンドをデフォルトにするか、設定で選択
- ファイルパスは `std::path` で統一
