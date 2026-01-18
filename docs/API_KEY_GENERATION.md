# APIキー生成の技術詳細

このドキュメントでは、Astros Perpetual APIキー生成の技術的な詳細について説明します。

## 目次

1. [概要](#概要)
2. [署名方式](#署名方式)
3. [Sui Personal Message署名](#sui-personal-message署名)
4. [実装詳細](#実装詳細)
5. [APIエンドポイント](#apiエンドポイント)
6. [トラブルシューティング](#トラブルシューティング)

## 概要

Astros PerpetualのAPIキー管理には、**Sui Personal Message署名**を使用します。これはトレーディングAPIで使用するHMAC-SHA256署名とは異なる署名方式です。

### 二重認証システム

Astros Perpetualは2種類の署名方式を使用します：

| 用途 | 署名方式 | 鍵の種類 |
|------|---------|----------|
| APIキー管理 | Sui Ed25519署名 | Suiウォレット秘密鍵 |
| トレーディングAPI | HMAC-SHA256署名 | API Secret |

### なぜ2種類の署名が必要か？

1. **APIキー管理（Sui署名）**:
   - ウォレットアドレスでユーザーを識別
   - ブロックチェーン秘密鍵による強力な認証
   - APIキーの生成・削除・一覧表示に使用

2. **トレーディングAPI（HMAC署名）**:
   - 高速な署名生成
   - API Secretによる対称鍵認証
   - 注文・ポジション管理など頻繁に呼ばれるAPIに使用

## 署名方式

### Sui Personal Message署名のプロセス

```
1. メッセージ生成
   ↓
2. Intent構築
   ↓
3. BCS ULEB128エンコーディング
   ↓
4. Blake2b-256ハッシュ化
   ↓
5. Ed25519署名
   ↓
6. Base64エンコード
```

### 詳細な手順

#### 1. メッセージ生成

APIキー生成用のメッセージは以下の形式：

```
Create API Key
Label: {label}
Timestamp: {timestamp_ms}
```

例：
```
Create API Key
Label: my-trading-bot
Timestamp: 1705571234567
```

#### 2. Intent構築

Suiでは、署名するデータの種類を示す「Intent」を付加します：

```rust
const INTENT_PERSONAL_MESSAGE: [u8; 3] = [3, 0, 0];
```

- `3` = `IntentScope::PersonalMessage`
- `0, 0` = バージョン情報

#### 3. BCS ULEB128エンコーディング

メッセージ長をBCS (Binary Canonical Serialization) のULEB128形式でエンコード：

```rust
fn bcs_uleb128_len(len: usize) -> Vec<u8> {
    let mut x = len as u64;
    let mut out = vec![];
    loop {
        let mut byte = (x & 0x7f) as u8;
        x >>= 7;
        if x != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if x == 0 {
            break;
        }
    }
    out
}
```

例：
- `len = 50` → `[50]`
- `len = 128` → `[128, 1]`
- `len = 255` → `[255, 1]`

#### 4. Blake2b-256ハッシュ化

```rust
use blake2::{Blake2b256, Digest};

let mut hasher = Blake2b256::new();
hasher.update(&INTENT_PERSONAL_MESSAGE);  // [3, 0, 0]
hasher.update(&bcs_uleb128_len(message.len()));
hasher.update(message.as_bytes());
let digest = hasher.finalize();
```

#### 5. Ed25519署名

```rust
use ed25519_dalek::SigningKey;

let signing_key = SigningKey::from_bytes(&seed);
let signature = signing_key.sign(&digest);
```

#### 6. Base64エンコード

署名結果は以下の形式でBase64エンコード：

```
flag (1 byte) || signature (64 bytes) || public_key (32 bytes)
```

- `flag` = `0x00` (Ed25519を示す)
- `signature` = 64バイトのEd25519署名
- `public_key` = 32バイトの公開鍵

```rust
let mut result = vec![0x00];  // flag
result.extend_from_slice(&signature.to_bytes());
result.extend_from_slice(&verifying_key.to_bytes());
let encoded = BASE64.encode(&result);
```

## Sui Personal Message署名

### Sui Intentの種類

Suiでは以下のIntent Scopeが定義されています：

```rust
pub enum IntentScope {
    TransactionData = 0,
    TransactionEffects = 1,
    CheckpointSummary = 2,
    PersonalMessage = 3,
}
```

APIキー管理では **PersonalMessage (3)** を使用します。

### アドレス導出

Sui アドレスは公開鍵から以下の手順で導出されます：

```rust
pub fn derive_sui_address_ed25519(pubkey_32: &[u8; 32]) -> String {
    use blake2::{Blake2b256, Digest};

    // flag || pubkey
    let mut data = vec![0x00];  // Ed25519 flag
    data.extend_from_slice(pubkey_32);

    // Blake2b-256 hash
    let hash = Blake2b256::digest(&data);

    // Hex encode
    format!("0x{}", hex::encode(&hash[..]))
}
```

## 実装詳細

### Rustコード例

```rust
use astros_sui::{SuiEd25519, msg_create_api_key};
use astros_apikey::{ApiKeyClient, ApplyRequest};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 1. Suiウォレット初期化
    let private_key = std::env::var("SUI_PRIVATE_KEY")?;
    let sui = SuiEd25519::from_private_key_str(&private_key)?;

    // 2. APIクライアント初期化
    let client = ApiKeyClient::new("https://api.astros.ag");

    // 3. サーバー時刻取得
    let timestamp = client.server_time_ms().await?;

    // 4. メッセージ生成
    let label = "my-trading-bot";
    let message = msg_create_api_key(label, timestamp);

    // 5. Sui Personal Message署名
    let signature = sui.sign_personal_message_base64(&message)?;

    // 6. APIリクエスト作成
    let request = ApplyRequest {
        address: sui.address.clone(),
        label: label.to_string(),
        ipWhitelist: None,
        timestamp,
        signature,
    };

    // 7. API呼び出し
    let response = client.apply(request).await?;

    println!("API Key: {}", response.api_key);
    println!("API Secret: {}", response.api_secret);

    Ok(())
}
```

## APIエンドポイント

### 1. APIキー生成

**エンドポイント**: `POST /api/contract-sub-provider/user/apikey/apply`

**リクエスト**:
```json
{
  "address": "0x1234567890abcdef...",
  "label": "my-trading-bot",
  "ipWhitelist": "1.2.3.4,5.6.7.8",
  "timestamp": 1705571234567,
  "signature": "AHs7fD3k2l..."
}
```

**レスポンス**:
```json
{
  "error": false,
  "code": 200,
  "msg": "success",
  "data": {
    "apiKey": "UK_a1b2c3d4e5f6g7h8",
    "apiSecret": "sk_xxxxxxxxxxxxxxxxxxxxxxxxxxxx",
    "label": "my-trading-bot",
    "signType": 1,
    "status": 0,
    "createTime": "2025-01-18 10:00:00"
  }
}
```

**ステータスコード**:
- `0` = 審査待ち
- `1` = 有効
- `2` = 無効

### 2. APIキー一覧

**エンドポイント**: `POST /api/contract-sub-provider/user/apikey/list`

**メッセージ**:
```
List API Keys
Timestamp: {timestamp_ms}
```

**リクエスト**:
```json
{
  "address": "0x1234567890abcdef...",
  "timestamp": 1705571234567,
  "signature": "AHs7fD3k2l..."
}
```

### 3. APIキー削除

**エンドポイント**: `POST /api/contract-sub-provider/user/apikey/remove`

**メッセージ**:
```
Delete API Key
API Key: {api_key}
Timestamp: {timestamp_ms}
```

**リクエスト**:
```json
{
  "address": "0x1234567890abcdef...",
  "apiKey": "UK_a1b2c3d4e5f6g7h8",
  "timestamp": 1705571234567,
  "signature": "AHs7fD3k2l..."
}
```

### 4. サーバー時刻取得

**エンドポイント**: `GET /api/third/info/time`

**レスポンス**:
```json
{
  "error": false,
  "code": 200,
  "msg": "success",
  "data": 1705571234567
}
```

## HTTPヘッダー要件

Astros APIはCloudFrontとCloudflareでWAF (Web Application Firewall) 保護されています。プログラムからのアクセスには、ブラウザライクなHTTPヘッダーが必要です。

### 必須ヘッダー

本SDKでは以下のヘッダーを自動的に追加します：

```
User-Agent: Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36
Accept: application/json
Accept-Language: en-US,en;q=0.9
Origin: https://astros.ag
Referer: https://astros.ag/
Content-Type: application/json (POSTリクエスト時)
```

### 実装詳細

- `ApiKeyClient`: 初期化時にブラウザUA付きのHTTPクライアントを構築
- `AstrosRestClient`: 同様にブラウザUA付きクライアントを使用
- すべてのリクエストに`add_common_headers()`で必須ヘッダーを追加

これらのヘッダーがない場合、CloudFrontレベルで**403 Forbidden**エラーが返されます。

## トラブルシューティング

### 1. User does not exist エラー（コード4028）

**症状**:
```
Error: API key apply failed: USER_NOT_EXIST (4028) - User does not exist -
wallet must be registered on https://astros.ag first.
```

**原因**: 使用しているSuiウォレットがAstros.agに登録されていない

**解決策**:
1. https://astros.ag にアクセス
2. 使用するSui Walletを接続
3. アカウント登録を完了（新規登録またはサインイン）
4. 登録完了後、再度APIキー生成を試行

**確認方法**:
```bash
# 使用しているウォレットアドレスを確認
cargo run -p astros-cli -- apikey apply --label test --dry-run
# => Address: 0x... が表示される

# このアドレスがAstros.agに登録されているか確認
```

### 2. 403 Forbidden エラー

**症状**:
```html
<!DOCTYPE HTML PUBLIC "-//W3C//DTD HTML 4.01 Transitional//EN"...>
<H1>403 ERROR</H1>
<H2>The request could not be satisfied.</H2>
Request blocked.
```

**原因**: ブラウザライクなHTTPヘッダーが不足している（古いバージョンのSDK）

**解決策**:
- 最新バージョンのSDKを使用（v0.1.0以降はヘッダーを自動追加）
- 古いバージョンを使用している場合は、`git pull`して再ビルド：
  ```bash
  git pull origin main
  cargo build --release
  ```

### 3. Timestamp expired エラー（コード2001）

**症状**:
```
API error (code 2001): Timestamp expired
```

**原因**: ローカル時刻とサーバー時刻のずれ

**解決策**:
```bash
# サーバー時刻を使用
cargo run -p astros-cli -- apikey apply --label my-bot --use-server-time=true
```

または、システム時刻を同期：
```bash
# Linux/macOS
sudo ntpdate -s time.nist.gov

# Windows
w32tm /resync
```

### 4. Invalid signature エラー（コード2003）

**症状**:
```
API error (code 2003): Invalid signature
```

**原因**:
- 秘密鍵のフォーマットが間違っている
- メッセージ形式が間違っている
- 署名プロセスのバグ

**デバッグ方法**:
```bash
# Dry-runで署名とメッセージを確認
cargo run -p astros-cli -- apikey apply --label test --dry-run
```

出力例：
```
=== Dry Run Mode ===
Address:   0x1234567890abcdef...
Label:     test
Timestamp: 1705571234567

Message to sign:
Create API Key
Label: test
Timestamp: 1705571234567

Signature (base64): AHs7fD3k2l...

=== Request JSON ===
{
  "address": "0x1234567890abcdef...",
  "label": "test",
  ...
}
```

### 5. 秘密鍵フォーマットエラー

**症状**:
```
Failed to parse SUI_PRIVATE_KEY
```

**サポートされている形式**:

1. **Bech32形式** (推奨):
   ```
   suiprivkey1qqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqqq
   ```

2. **Base64形式**:
   ```
   AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=
   ```

**確認方法**:
```bash
# Sui CLIで秘密鍵をエクスポート
sui keytool export --key-identity <address> --json false
```

### 6. APIキーが使用できない（コード2002）

**症状**: APIキーは生成されたが、トレーディングAPIで使用できない

**原因**: APIキーが審査中

**確認方法**:
```bash
# APIキーの検証
cargo run -p astros-cli -- apikey verify

# 一覧で status を確認
cargo run -p astros-cli -- apikey list
```

**ステータスの意味**:
- `status: 0` = 審査待ち（1-2営業日）
- `status: 1` = 有効
- `status: 2` = 無効

## 参照

- [SETUP.md](./SETUP.md) - セットアップガイド
- [ARCHITECTURE.md](./ARCHITECTURE.md) - システムアーキテクチャ
- [Sui Documentation - Signatures](https://docs.sui.io/concepts/cryptography/transaction-auth/signatures)
- [BCS Specification](https://github.com/diem/bcs)
- [Blake2 Hash Function](https://www.blake2.net/)
