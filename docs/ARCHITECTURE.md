# Astros Perpetual アーキテクチャ設計書

このドキュメントでは、Astros Perpetual Trading SystemのRust実装における設計思想、アーキテクチャ、技術詳細について説明します。

## 目次

1. [システム概要](#システム概要)
2. [アーキテクチャ図](#アーキテクチャ図)
3. [コンポーネント詳細](#コンポーネント詳細)
4. [データフロー](#データフロー)
5. [署名プロセス](#署名プロセス)
6. [状態管理](#状態管理)
7. [永続化とデータベース](#永続化とデータベース)
8. [エラーハンドリング](#エラーハンドリング)
9. [並行処理モデル](#並行処理モデル)
10. [セキュリティ](#セキュリティ)

## システム概要

Astros Perpetual Trading Systemは、Astros取引所のREST APIとWebSocket APIを利用した、高性能・型安全なトレーディングSDKです。

### 設計思想

- **モジュラー設計**: 各機能を独立したクレートとして実装
- **型安全**: コンパイル時の型チェックによるバグ防止
- **並行処理**: DashMapとTokioによる高速・安全な並行アクセス
- **耐障害性**: 自動再接続、リトライロジック、エラーハンドリング
- **精度保証**: Decimal型による浮動小数点誤差の排除

### 主要機能

- APIキー管理（Sui署名）
- REST API（注文、ポジション、履歴、資金調達率など）
- WebSocket（リアルタイムデータストリーム）
- 状態管理（DashMap）
- SQLite永続化
- オーケストレーションエンジン

### 実装状況（2026-02-02）

- 実装済み: APIキー管理、REST（public market data + 注文/取消/照会の主要パス）、WebSocket購読（厳格パース含む）、状態管理、SQLite永続化、MarketSpecスナップショット、orders-exec（Normalize→Send→Confirm）、CLI（運用向けの発注/キャンセル/照会）
- 進行中: 依存ルール侵入防止の自動チェック（CI/スクリプト）、plan/risk/strategy の差し替え導線の整備、private query 系の 403/WAF 調査
- 未実装: `astros-balance`, `astros-orders`, `astros-history`, `astros-monitoring`（プレースホルダー）

### 未実装クレートの実装タスク（概要）

- `astros-balance`: REST残高取得の定期ポーリング、状態/DB同期、異常検知（残高不一致）
- `astros-orders`: 注文ライフサイクル管理（作成/更新/取消）、状態マージ、OrderView生成
- `astros-orders-exec`: 実行戦略（成行/指値/分割）、リトライ/冪等性、キャンセル/リプレース
- `astros-history`: fills/order_history のバックフィル、カーソル管理、永続化
- `astros-monitoring`: ヘルスチェック、メトリクス、リコネクト/遅延監視

## アーキテクチャ図

```
┌─────────────────────────────────────────────────────────────────┐
│                        astros-cli                               │
│                    (CLI Interface)                              │
└────────────────────────────┬────────────────────────────────────┘
                             │
                             ▼
┌─────────────────────────────────────────────────────────────────┐
│                      astros-engine                              │
│               (Orchestration Layer)                             │
│  ┌──────────────┐  ┌──────────────┐  ┌──────────────┐         │
│  │ REST Client  │  │ WS Client    │  │ State Sync   │         │
│  └──────────────┘  └──────────────┘  └──────────────┘         │
└───┬─────────┬──────────┬──────────────────┬───────────┬────────┘
    │         │          │                  │           │
    ▼         ▼          ▼                  ▼           ▼
┌─────────┐ ┌──────┐ ┌──────────┐    ┌──────────┐ ┌─────────┐
│astros-  │ │astros│ │ astros-  │    │ astros-  │ │ astros- │
│rest     │ │-ws   │ │ state    │    │ store    │ │ apikey  │
│         │ │      │ │          │    │          │ │         │
│(REST    │ │(Web  │ │(DashMap) │    │(SQLite)  │ │(Sui     │
│ API)    │ │Socket│ │          │    │          │ │ Signing)│
└────┬────┘ └──┬───┘ └─────┬────┘    └─────┬────┘ └────┬────┘
     │         │            │               │           │
     └─────────┴────────────┴───────────────┴───────────┘
                             │
                ┌────────────┴────────────┐
                │                         │
         ┌──────▼──────┐          ┌──────▼──────┐
         │astros-signing│          │ astros-sui  │
         │(HMAC-SHA256) │          │ (Ed25519)   │
         └──────┬───────┘          └──────┬──────┘
                │                         │
         ┌──────▼──────┐          ┌──────▼──────┐
         │astros-types │          │astros-error │
         │(Common Types)│          │(Error Types)│
         └─────────────┘          └─────────────┘
                ▲
                │
         ┌──────┴──────┐
         │astros-config│
         │(Environment)│
         └─────────────┘
```

## コンポーネント詳細

### 1. astros-types

**責務**: 共通型定義と基本データ構造

- **主要な型**:
  - `Decimal`: rust_decimalによる高精度数値型
  - `OrderId`, `PositionId`: Newtype パターンによる型安全ID
  - `Order`, `Position`, `Account`: ドメインモデル
  - `OrderRequest`, `PositionResponse`: API Request/Response

- **設計方針**:
  - Newtype パターンで型の混同を防止
  - serde によるシリアライゼーション対応
  - Copy/Clone トレイトの適切な実装

### 2. astros-error

**責務**: 統一されたエラーハンドリング

- **エラー型**:
  ```rust
  pub enum AstrosError {
      RestApi { code: i32, msg: String },
      WebSocket { reason: String },
      Database { source: sqlx::Error },
      Config { msg: String },
      Signature { msg: String },
      // ...
  }
  ```

- **リトライロジック**:
  - 一時的なネットワークエラーは自動リトライ
  - 指数バックオフ（exponential backoff）
  - 最大リトライ回数の設定

### 3. astros-signing

**責務**: HMAC-SHA256署名生成（トレーディングAPI用）

- **署名対象**:
  1. **クエリパラメータ**: `key1=value1&key2=value2` (ソート済み)
  2. **JSONボディ**: 正規化JSON（最小化・キーソート）
  3. **WebSocket認証**: タイムスタンプ文字列

- **実装**:
  ```rust
  pub fn sign_query(params: &BTreeMap<String, String>, secret: &str) -> String
  pub fn sign_json_body(body: &impl Serialize, secret: &str) -> String
  pub fn sign_timestamp(timestamp_ms: i64, secret: &str) -> String
  ```

- **出力**: 小文字16進数（例: `a3f5c2...`）

### 4. astros-sui

**責務**: Sui Ed25519署名（APIキー管理用）

- **署名プロセス**:
  1. Intent構築: `[3, 0, 0]` (PersonalMessage)
  2. メッセージ長のBCS ULEB128エンコーディング
  3. Blake2b-256ハッシュ化
  4. Ed25519署名
  5. Base64エンコード: `flag(0x00) || sig(64) || pubkey(32)`

- **主要関数**:
  ```rust
  pub struct SuiEd25519 {
      signing: SigningKey,
      pub address: String,
  }

  impl SuiEd25519 {
      pub fn from_private_key_str(pk: &str) -> Result<Self>
      pub fn sign_personal_message_base64(&self, msg: &str) -> Result<String>
  }

  pub fn msg_create_api_key(label: &str, ts: i64) -> String
  pub fn msg_list_api_keys(ts: i64) -> String
  pub fn msg_delete_api_key(api_key: &str, ts: i64) -> String
  ```

### 5. astros-apikey

**責務**: APIキー管理クライアント

- **エンドポイント**:
  - `POST /api/contract-sub-provider/user/apikey/apply` - APIキー生成
  - `POST /api/contract-sub-provider/user/apikey/list` - キー一覧
  - `POST /api/contract-sub-provider/user/apikey/remove` - キー削除
  - `GET /api/third/info/time` - サーバー時刻取得

- **リクエスト例**:
  ```rust
  pub struct ApplyRequest {
      pub address: String,
      pub label: String,
      pub ipWhitelist: Option<String>,
      pub timestamp: i64,
      pub signature: String,  // Sui Ed25519署名
  }
  ```

### 6. astros-rest

**責務**: REST APIクライアント

- **主要メソッド**:
  ```rust
  impl AstrosRestClient {
      pub async fn sync_server_time(&self) -> Result<i64>
      pub async fn account(&self) -> Result<Account>
      pub async fn positions(&self, symbol: &str) -> Result<Vec<Position>>
      pub async fn place_order(...) -> Result<Order>
      pub async fn cancel_order(&self, order_id: &str) -> Result<bool>
      pub async fn funding_rate(&self, symbol: &str) -> Result<FundingRate>
      // ...
  }
  ```

- **認証フロー**:
  1. タイムスタンプ生成（サーバー時刻 + オフセット）
  2. リクエストボディの署名生成
  3. `X-API-KEY`, `X-TIMESTAMP`, `X-SIGNATURE` ヘッダ追加
  4. リクエスト送信

### 7. astros-ws

**責務**: WebSocketクライアント

- **機能**:
  - 自動接続・再接続
  - Pingハートビート（30秒間隔）
  - チャネル購読（ticker, orderbook, trades, orders, positions）
  - メッセージパース

- **接続フロー**:
  ```
  1. WebSocket接続
  2. 認証メッセージ送信
      {
        "event": "auth",
        "params": {
          "apiKey": "UK_...",
          "timestamp": "1705571234567",
          "signature": "a3f5c2..."
        }
      }
  3. 購読リクエスト
      {
        "event": "subscribe",
        "params": { "channel": "ticker.BTC-USDT-PERP" }
      }
  4. メッセージ受信ループ
  ```

- **再接続ロジック**:
  - 接続エラー時: 指数バックオフで再接続
  - Pongタイムアウト時: 再接続
  - 手動切断: 自動再接続なし

### 8. astros-state

**責務**: 高速・並行アクセス対応の状態管理

- **データ構造**:
  ```rust
  pub struct AstrosState {
      orders: DashMap<OrderId, Order>,
      positions: DashMap<String, Position>,  // symbol -> Position
      account: Arc<RwLock<Option<Account>>>,
      tickers: DashMap<String, Ticker>,
  }
  ```

- **DashMap の利点**:
  - ロックフリーの読み取り（高速）
  - 並行書き込み対応
  - `HashMap` と同じAPI

- **使用例**:
  ```rust
  // 注文追加
  state.orders.insert(order.id.clone(), order);

  // ポジション取得
  if let Some(pos) = state.positions.get("BTC-USDT-PERP") {
      println!("Size: {}", pos.size);
  }

  // アカウント更新
  *state.account.write().unwrap() = Some(account);
  ```

### 9. astros-store

**責務**: SQLite永続化

- **テーブル設計**:
  ```sql
  -- 注文履歴
  CREATE TABLE orders (
      id TEXT PRIMARY KEY,
      symbol TEXT NOT NULL,
      side TEXT NOT NULL,
      order_type TEXT NOT NULL,
      size TEXT NOT NULL,
      price TEXT,
      status TEXT NOT NULL,
      created_at INTEGER NOT NULL,
      updated_at INTEGER NOT NULL
  );

  -- ポジション
  CREATE TABLE positions (
      symbol TEXT PRIMARY KEY,
      side TEXT NOT NULL,
      size TEXT NOT NULL,
      entry_price TEXT NOT NULL,
      liquidation_price TEXT,
      unrealized_pnl TEXT NOT NULL,
      updated_at INTEGER NOT NULL
  );

  -- アカウント
  CREATE TABLE account (
      id INTEGER PRIMARY KEY CHECK (id = 1),
      available_balance TEXT NOT NULL,
      total_balance TEXT NOT NULL,
      updated_at INTEGER NOT NULL
  );
  ```

- **操作**:
  ```rust
  impl AstrosStore {
      pub async fn save_order(&self, order: &Order) -> Result<()>
      pub async fn load_orders(&self) -> Result<Vec<Order>>
      pub async fn save_position(&self, pos: &Position) -> Result<()>
      pub async fn load_positions(&self) -> Result<Vec<Position>>
      pub async fn save_account(&self, acc: &Account) -> Result<()>
  }
  ```

### 10. astros-engine

**責務**: 全コンポーネントのオーケストレーション

- **構成**:
  ```rust
  pub struct AstrosEngine {
      rest: AstrosRestClient,
      ws: AstrosWsClient,
      state: Arc<AstrosState>,
      store: Arc<AstrosStore>,
  }
  ```

- **起動フロー**:
  ```
  1. 設定ロード（.env, config/）
  2. RESTクライアント初期化
  3. WebSocketクライアント初期化
  4. 状態管理初期化
  5. SQLiteストア初期化
  6. 永続化データロード
  7. WebSocket接続
  8. 定期的な状態同期開始
  ```

- **同期ループ**:
  ```rust
  loop {
      // WebSocketメッセージ受信
      if let Some(msg) = ws.next_message().await {
          // 状態更新
          state.update_from_ws(msg);
          // 永続化
          store.save_state(&state).await?;
      }

      // 定期的なREST同期（1分ごと）
      if last_sync.elapsed() > Duration::from_secs(60) {
          let account = rest.account().await?;
          state.update_account(account);
          store.save_account(&account).await?;
      }
  }
  ```

### 11. astros-cli

**責務**: コマンドラインインターフェース

- **サブコマンド**:
  - `astros apikey apply --label <LABEL>` - APIキー生成
  - `astros apikey list` - キー一覧
  - `astros apikey remove --api-key <KEY>` - キー削除
  - `astros apikey verify` - キー検証

- **実装**:
  - clap による引数パース
  - dotenvy による .env ロード
  - カラフルな出力（成功・エラー）
  - Dry-run モード対応

## データフロー

### 注文フロー

```
User Code
   │
   ▼
engine.place_order(symbol, side, size)
   │
   ▼
astros-rest: POST /api/contract/account/order
   │
   ├─ astros-signing: HMAC-SHA256署名生成
   ├─ HTTP リクエスト送信
   │
   ▼
Astros API
   │
   ▼
Order Response
   │
   ▼
astros-state: orders.insert(order_id, order)
   │
   ▼
astros-store: save_order(order)
   │
   ▼
SQLite: INSERT INTO orders
```

### WebSocketデータフロー

```
Astros WebSocket Server
   │
   │ (order update message)
   ▼
astros-ws: recv()
   │
   │ parse JSON
   ▼
WsMessage::OrderUpdate(order)
   │
   ▼
astros-engine: handle_ws_message()
   │
   ▼
astros-state: orders.insert(order_id, order)
   │
   ▼
astros-store: save_order(order)
   │
   ▼
SQLite: UPDATE orders
```

## 署名プロセス

### トレーディングAPI署名（HMAC-SHA256）

```rust
// 1. タイムスタンプ生成
let timestamp = server_time + time_offset;

// 2. ボディ準備
let body = OrderRequest {
    symbol: "BTC-USDT-PERP",
    side: "buy",
    orderType: "market",
    size: Decimal::from_str("1.0")?,
};

// 3. 正規化JSON生成（最小化・キーソート）
let json = serde_json::to_string(&body)?;

// 4. 署名生成
let signature = sign_json_body(&body, api_secret);

// 5. ヘッダ追加
headers.insert("X-API-KEY", api_key);
headers.insert("X-TIMESTAMP", timestamp.to_string());
headers.insert("X-SIGNATURE", signature);
```

### APIキー管理署名（Sui Ed25519）

```rust
// 1. Suiウォレット初期化
let sui = SuiEd25519::from_private_key_str(private_key)?;

// 2. メッセージ生成
let msg = msg_create_api_key("my-bot", timestamp);
// => "Create API Key\nLabel: my-bot\nTimestamp: 1705571234567"

// 3. Personal Message署名
//    Intent: [3, 0, 0]
//    BCS ULEB128: message.len()
//    Hash: Blake2b-256(intent || uleb128 || message)
//    Sign: Ed25519.sign(hash)
//    Output: Base64(flag || sig || pubkey)
let signature = sui.sign_personal_message_base64(&msg)?;

// 4. リクエスト作成
let req = ApplyRequest {
    address: sui.address,
    label: "my-bot",
    ipWhitelist: None,
    timestamp,
    signature,
};

// 5. API呼び出し
let res = client.apply(req).await?;
```

## 状態管理

### 状態の種類

1. **リアルタイム状態** (astros-state):
   - 注文（進行中のみ）
   - ポジション（現在のみ）
   - アカウント残高
   - ティッカー

2. **永続化状態** (astros-store):
   - 注文履歴（すべて）
   - ポジション履歴
   - アカウント履歴

### 同期戦略

- **WebSocket優先**: リアルタイム更新はWebSocketから受信
- **REST補完**: 接続断や初回ロード時にRESTで同期
- **定期同期**: 1分ごとにRESTでアカウント情報を同期
- **永続化**: 状態変更時に即座にSQLiteへ保存

## 永続化とデータベース

### SQLiteの選択理由

- **組み込み型**: 別プロセス不要
- **トランザクション**: ACID特性
- **軽量**: 単一ファイル
- **高速**: インデックス対応

### マイグレーション

```rust
// crates/astros-store/src/schema.sql
CREATE TABLE IF NOT EXISTS orders (...);
CREATE INDEX idx_orders_symbol ON orders(symbol);
CREATE INDEX idx_orders_created_at ON orders(created_at);

CREATE TABLE IF NOT EXISTS positions (...);
CREATE INDEX idx_positions_symbol ON positions(symbol);

CREATE TABLE IF NOT EXISTS account (...);
```

### クエリ例

```rust
// 注文保存
sqlx::query(
    "INSERT INTO orders (id, symbol, side, order_type, size, price, status, created_at, updated_at)
     VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)
     ON CONFLICT(id) DO UPDATE SET
       status = excluded.status,
       updated_at = excluded.updated_at"
)
.bind(&order.id.0)
.bind(&order.symbol)
.bind(&order.side)
.bind(&order.order_type)
.bind(order.size.to_string())
.bind(order.price.map(|p| p.to_string()))
.bind(&order.status)
.bind(order.created_at)
.bind(order.updated_at)
.execute(&self.pool)
.await?;
```

## エラーハンドリング

### エラーの種類

```rust
pub enum AstrosError {
    // API エラー
    RestApi { code: i32, msg: String },
    WebSocket { reason: String },

    // インフラエラー
    Database { source: sqlx::Error },
    Network { source: reqwest::Error },

    // ビジネスロジックエラー
    InvalidOrder { reason: String },
    InsufficientBalance { required: Decimal, available: Decimal },

    // 認証エラー
    Signature { msg: String },
    Unauthorized,
}
```

### リトライ戦略

```rust
pub async fn retry_with_backoff<F, T>(
    mut f: F,
    max_retries: u32,
) -> Result<T>
where
    F: FnMut() -> Result<T>,
{
    let mut retries = 0;
    loop {
        match f() {
            Ok(v) => return Ok(v),
            Err(e) if retries < max_retries && e.is_retryable() => {
                let delay = Duration::from_millis(100 * 2_u64.pow(retries));
                tokio::time::sleep(delay).await;
                retries += 1;
            }
            Err(e) => return Err(e),
        }
    }
}
```

## 並行処理モデル

### Tokio非同期ランタイム

- **マルチスレッド**: work-stealing スケジューラ
- **タスク**: `tokio::spawn` で並行実行
- **チャネル**: `mpsc`, `broadcast` でタスク間通信

### DashMapによるロックフリー状態管理

```rust
// 読み取り（ロックなし）
if let Some(order) = state.orders.get(&order_id) {
    println!("{:?}", *order);
}

// 書き込み（部分ロック）
state.orders.insert(order_id, order);

// 更新
state.orders.alter(&order_id, |_, mut order| {
    order.status = "filled".to_string();
    order
});
```

### Arc による安全な共有

```rust
let state = Arc::new(AstrosState::new());
let state_clone = Arc::clone(&state);

tokio::spawn(async move {
    // state_clone を使用
});
```

## セキュリティ

### 認証情報の保護

```rust
use secrecy::{SecretString, ExposeSecret};

pub struct AstrosConfig {
    pub api_key: String,
    pub api_secret: SecretString,  // ログ出力されない
}

// 使用時のみ expose
let signature = sign(&body, config.api_secret.expose_secret());
```

### タイムスタンプ検証

- サーバー時刻とのオフセット管理
- 署名リプレイ攻撃防止
- 5秒以内のタイムスタンプのみ有効

### IPホワイトリスト

APIキー生成時にIP制限を設定可能：

```bash
astros apikey apply --label my-bot --ip-whitelist "1.2.3.4,5.6.7.8"
```

## まとめ

Astros Perpetual Trading Systemは、以下の設計原則に基づいています：

1. **型安全性**: コンパイル時エラー検出
2. **モジュラー**: 独立したクレート構成
3. **並行処理**: DashMap + Tokio
4. **耐障害性**: 自動再接続・リトライ
5. **精度**: Decimal による金額計算
6. **セキュリティ**: SecretString, 署名検証

この設計により、高速・安全・保守しやすいトレーディングシステムを実現しています。

## 参照

- [SETUP.md](./SETUP.md) - セットアップガイド
- [API_KEY_GENERATION.md](./API_KEY_GENERATION.md) - APIキー生成詳細
- [Astros公式ドキュメント](https://naviprotocol.gitbook.io/astros)
- [Sui Documentation](https://docs.sui.io/)
