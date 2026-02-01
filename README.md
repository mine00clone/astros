# Astros Perpetual - Rust Trading SDK

Astros Perpetual取引所のRust製APIクライアントおよびトレーディングSDKです。REST API、WebSocket、状態管理、永続化、APIキー管理の主要機能を提供します（実装状況は下記参照）。

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue.svg)](LICENSE)
[![Rust Version](https://img.shields.io/badge/rust-1.75%2B-orange.svg)](https://www.rust-lang.org/)

## プロジェクト状態

**⚠️ 進捗中** - 基盤機能は実装済みですが、一部クレートと処理が未実装/プレースホルダーです。

### 実装済み
- ✅ APIキー管理（Sui署名による生成・削除・検証）
- ✅ REST APIクライアント（主要エンドポイント）
- ✅ WebSocketクライアント（自動再接続・購読）
- ✅ 状態管理（DashMapによる並行アクセス対応）
- ✅ SQLite永続化
- ✅ CLIツール

### 進行中 / 未実装
- 🚧 オーケストレーションエンジン（WSイベント→状態/DB反映の一部が未実装）
- 🚧 専用クレート（balance/orders/history/monitoring/orders-exec）はプレースホルダー

詳細な検証状況は `dev/status.md` を参照してください。

### 検証済みエンドポイント（2026-02-01）
- REST: `/api/third/info/time`, `/api/third/hot/order/balance`, `/api/third/order/selectContractCurrentEntrustList`,
  `/api/third/v1/trade/fillHistory`, `/api/third/v1/orders/histories`（一部で system error あり）
- REST(公開): `/api/third/info/pairs`
- WS: `api_account`, `api_entrust`, `api_position`, `api_deal_user`（購読メッセージ送信まで確認）

## 特徴

### 🔐 セキュリティ

- **二重認証システム**:
  - Sui Ed25519署名（APIキー管理）
  - HMAC-SHA256署名（トレーディングAPI）
- IPホワイトリスト対応
- タイムスタンプ検証とサーバー時刻同期
- シークレットのSecureString管理

### ⚡ パフォーマンス

- **型安全**: Decimal型による精度保証、Newtype パターン
- **並行処理**: DashMapによるロックフリー状態管理
- **非同期I/O**: Tokioランタイム
- **自動再接続**: WebSocket接続の耐障害性

### 🛠️ 開発者体験

- モジュラー設計（独立したクレート）
- 統一されたエラーハンドリング
- 包括的なドキュメント（日本語）
- コピペで動くサンプルコード

## クイックスタート

### 前提条件

- Rust 1.75以上
- Suiウォレット（APIキー生成用）
- Astrosアカウント（https://astros.ag）

### インストール

```bash
# リポジトリのクローン
git clone https://github.com/your-org/astros.git
cd astros

# ビルド
cargo build --release

# CLIツールのみビルド
cargo build --release -p astros-cli
```

### 環境設定

```bash
# .envファイルを作成
cp .env.example .env

# エディタで編集（Sui秘密鍵とAPI認証情報を設定）
vim .env
```

### APIキーの生成

```bash
# APIキー生成（審査が必要：1-2営業日）
cargo run -p astros-cli -- apikey apply --label my-trading-bot

# 生成されたキーを.envに追加
echo "ASTROS_API_KEY=UK_..." >> .env
echo "ASTROS_API_SECRET=sk_..." >> .env

# キーの検証
cargo run -p astros-cli -- apikey verify
```

詳細は **[docs/SETUP.md](./docs/SETUP.md)** を参照してください。

## 使用例

### REST API

```rust
use astros_rest::AstrosRestClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let client = AstrosRestClient::new(
        "https://api.astros.ag",
        "UK_your_api_key",
        "sk_your_api_secret",
        None,
    );

    // サーバー時刻同期
    client.sync_server_time().await?;

    // アカウント情報取得
    let account = client.account().await?;
    println!("Balance: {}", account.available_balance);

    // ポジション取得
    let positions = client.positions("BTC-USDT-PERP").await?;
    for pos in positions {
        println!("Position: {} @ {}", pos.size, pos.entry_price);
    }

    // 成行注文
    let order = client.place_order(
        "BTC-USDT-PERP",
        "buy",
        "market",
        1.0,
        None,
        None,
        None,
    ).await?;
    println!("Order placed: {}", order.order_id);

    Ok(())
}
```

### WebSocket

```rust
use astros_ws::{AstrosWsClient, WsConfig};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = WsConfig {
        url: "wss://api.astros.ag/api/market/ws".to_string(),
        api_key: "UK_your_api_key".to_string(),
        api_secret: "sk_your_api_secret".to_string(),
        ..Default::default()
    };

    let ws = AstrosWsClient::new(config);
    ws.connect().await?;

    // ティッカーを購読
    ws.subscribe_ticker("BTC-USDT-PERP").await?;

    // メッセージ受信
    loop {
        if let Some(msg) = ws.next_message().await {
            println!("Received: {:?}", msg);
        }
    }
}
```

### 統合エンジン

```rust
use astros_engine::{AstrosEngine, EngineConfig};
use std::time::Duration;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = EngineConfig::from_env()?;
    let engine = AstrosEngine::new(config).await?;

    // エンジン起動（REST + WebSocket + State + Store）
    engine.start().await?;

    // 取引ロジック実装
    loop {
        // エンジンから状態を取得して取引判断
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}
```

## プロジェクト構造

```
astros/
├── crates/
│   ├── astros-types/       # 共通型定義（Order, Position, Decimal等）
│   ├── astros-error/       # エラー型とリトライロジック
│   ├── astros-signing/     # HMAC-SHA256署名（トレーディングAPI用）
│   ├── astros-config/      # 環境設定管理
│   ├── astros-sui/         # Sui Ed25519署名（APIキー管理用）
│   ├── astros-apikey/      # APIキー管理クライアント
│   ├── astros-rest/        # REST APIクライアント（全エンドポイント）
│   ├── astros-ws/          # WebSocketクライアント（自動再接続）
│   ├── astros-state/       # 状態管理（DashMap）
│   ├── astros-store/       # 永続化（SQLite）
│   ├── astros-engine/      # オーケストレーション層
│   └── astros-cli/         # CLIツール（APIキー管理）
├── docs/
│   ├── SETUP.md           # セットアップガイド
│   ├── ARCHITECTURE.md    # アーキテクチャ設計書
│   └── API_KEY_GENERATION.md  # APIキー生成詳細
├── .env.example           # 環境変数テンプレート
├── Cargo.toml             # ワークスペース設定
└── README.md              # このファイル
```

## CLIツール

### APIキー管理

```bash
# APIキー生成
astros apikey apply --label my-bot

# 生成したキー一覧
astros apikey list

# キーの検証
astros apikey verify --api-key UK_... --api-secret sk_...

# キーの削除
astros apikey remove --api-key UK_...

# Dry-run（署名とcurlコマンド表示のみ）
astros apikey apply --label test --dry-run
```

詳細は `astros --help` を参照してください。

## テスト

```bash
# 全テスト実行（45個のテスト）
cargo test

# 特定のクレートのテスト
cargo test -p astros-sui
cargo test -p astros-rest
cargo test -p astros-ws
cargo test -p astros-engine

# ログ出力付き
RUST_LOG=debug cargo test -- --nocapture
```

## 重要な技術仕様

### Decimal精度

すべての金額は `rust_decimal::Decimal` を使用（浮動小数点数は使用しません）。APIは文字列形式（例: `"3500"`, `"0.02"`）で数値を返し、自動的に `Decimal` にデシリアライズされます。

### 署名方式

#### トレーディングAPI（HMAC-SHA256）

- クエリ/フォームパラメータ: キーでソート、`k=v&k2=v2` 形式
- JSONボディ: 最小化・キーソート（正規JSON）
- WebSocket: タイムスタンプ文字列のみ
- 全署名は小文字16進数

#### APIキー管理（Sui Ed25519）

- Intent Scope: PersonalMessage (3)
- ハッシュ: Blake2b-256
- 署名形式: Base64(flag || signature || pubkey)
- メッセージ: 複数行の定型フォーマット

### セキュリティ

- API Secretは `secrecy::SecretString` で保護（ログ出力されません）
- `.env` ファイルは git にコミットしない（`.gitignore` 設定済み）
- データベースファイルは git 管理対象外

## 開発

### ビルド

```bash
# 全クレートをビルド
cargo build --workspace

# リリースビルド
cargo build --release --workspace
```

### コード品質

```bash
# フォーマットチェック
cargo fmt --all --check

# Clippy（リント）
cargo clippy --workspace --all-targets

# ドキュメント生成
cargo doc --workspace --no-deps --open
```

## ドキュメント

- **[SETUP.md](./docs/SETUP.md)** - 環境構築とAPIキー生成の詳細手順
- **[ARCHITECTURE.md](./docs/ARCHITECTURE.md)** - システムアーキテクチャと設計思想
- **[API_KEY_GENERATION.md](./docs/API_KEY_GENERATION.md)** - APIキー生成の技術詳細
- **[Astros公式ドキュメント](https://naviprotocol.gitbook.io/astros)** - API仕様とリファレンス

## ライセンス

MIT OR Apache-2.0

## サポート

問題が発生した場合：

- **GitHub Issues**: https://github.com/your-org/astros/issues
- **公式ドキュメント**: https://naviprotocol.gitbook.io/astros
- **Discord**: https://discord.gg/astros

## コントリビューション

プルリクエストを歓迎します！大きな変更の場合は、まずIssueで議論してください。

## 免責事項

このソフトウェアは「現状のまま」提供され、いかなる保証もありません。取引は自己責任で行ってください。

## リファレンス

- [Astros Perpetual API Documentation](https://naviprotocol.gitbook.io/astros/astros-perpetual/astro-perp-api.md)
- [Sui Documentation](https://docs.sui.io/)
- [Rust Decimal](https://docs.rs/rust_decimal/)
