# Astros Perpetual セットアップガイド

このガイドでは、Astros Perpetual APIを使用するための環境構築手順を説明します。

## 前提条件

1. **Rust環境** (1.75以上)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Suiウォレット**
   - Sui Walletブラウザ拡張機能、またはSui CLIでウォレット作成
   - 秘密鍵のエクスポート（bech32またはBase64形式）

3. **⚠️ Astrosアカウント登録（必須）**
   - ⚠️ **重要**: APIキーを生成する前に、使用するSuiウォレットを https://astros.ag に登録する必要があります
   - 手順:
     1. https://astros.ag にアクセス
     2. 「Connect Wallet」でSui Walletを接続
     3. アカウント登録を完了（利用規約への同意等）
   - 未登録のウォレットでAPIキー生成を試みると、エラーコード4028「User does not exist」が返されます

## ステップ1: リポジトリのクローン

```bash
git clone https://github.com/your-org/astros.git
cd astros
```

## ステップ2: 環境変数の設定

```bash
# .envファイルを作成
cp .env.example .env

# エディタで編集
vim .env  # またはお好きなエディタ
```

**必須設定:**
```bash
# Sui秘密鍵（APIキー生成に必要）
SUI_PRIVATE_KEY=suiprivkey1...

# Astros API設定（APIキー生成後に設定）
ASTROS_API_KEY=UK_...
ASTROS_API_SECRET=sk_...
```

### Sui秘密鍵の取得方法

#### 方法1: Sui Walletブラウザ拡張機能から
1. Sui Wallet拡張機能を開く
2. Settings → Export Private Key
3. 表示された秘密鍵をコピー（suiprivkey1...形式）

#### 方法2: Sui CLIから
```bash
# Suiウォレットアドレス一覧
sui client addresses

# 秘密鍵をエクスポート
sui keytool export --key-identity <address> --json false
```

## ステップ3: ビルド

```bash
# 全クレートをビルド
cargo build --release

# CLIツールのみビルド
cargo build --release -p astros-cli
```

ビルドされたバイナリ: `target/release/astros`

## ステップ4: APIキーの生成

⚠️ **重要:** APIキーは審査が必要です（通常1-2営業日）

```bash
# Dry-run（署名とcurlコマンドのみ表示）
cargo run -p astros-cli -- apikey apply \
  --label my-trading-bot \
  --dry-run

# 実際にAPIキーを生成
cargo run -p astros-cli -- apikey apply \
  --label my-trading-bot
```

**成功時の出力例:**
```
✅ API Key Created Successfully!
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
API Key:    UK_a1b2c3d4e5f6g7h8
API Secret: sk_xxxxxxxxxxxxxxxxxxxxxxxxxxxx
Label:      my-trading-bot
Created:    2025-01-18 10:00:00
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━

⚠️  IMPORTANT:
   • API Secret is shown ONLY ONCE - save it securely!
   • Add to .env file:
     ASTROS_API_KEY=UK_a1b2c3d4e5f6g7h8
     ASTROS_API_SECRET=sk_xxxxxxxxxxxxxxxxxxxxxxxxxxxx
```

**⚠️ API Secretは1回のみ表示されます！** 必ず安全な場所に保存してください。

### IPホワイトリストの設定（オプション）

```bash
cargo run -p astros-cli -- apikey apply \
  --label my-trading-bot \
  --ip-whitelist "1.2.3.4,5.6.7.8"
```

## ステップ5: APIキーの確認

### 生成したキー一覧を表示

```bash
cargo run -p astros-cli -- apikey list
```

### APIキーが有効か検証

```bash
# .envに設定したキーで検証
cargo run -p astros-cli -- apikey verify \
  --api-key UK_... \
  --api-secret sk_...
```

**成功時の出力:**
```
🔍 Verifying API key: UK_...
✅ Server time synced: 1705571234567

✅ API Key is VALID and ACTIVE!
━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━
You can now use this API key for trading.
```

**エラー時（審査中）:**
```
❌ Failed to sync server time: API error (code 2002)

Possible reasons:
  • API key not yet approved
  • Invalid API key or secret
  • Network/connectivity issues
```

## ステップ6: .envファイルに追加

APIキーとシークレットを`.env`に追加：

```bash
echo "ASTROS_API_KEY=UK_..." >> .env
echo "ASTROS_API_SECRET=sk_..." >> .env
```

## ステップ7: テスト実行

```bash
# 全テストを実行
cargo test

# 特定のクレートのテスト
cargo test -p astros-sui
cargo test -p astros-rest
```

## ステップ8: CLIツールの使用

### パスを通す（オプション）

```bash
# バイナリをパスに追加
cp target/release/astros ~/.local/bin/

# または、エイリアスを設定
echo 'alias astros="cargo run -p astros-cli --"' >> ~/.bashrc
source ~/.bashrc
```

### 使用例

```bash
# APIキー生成
astros apikey apply --label my-bot

# キー一覧
astros apikey list

# キー削除
astros apikey remove --api-key UK_...

# キー検証
astros apikey verify
```

## トラブルシューティング

### 1. ビルドエラー

```bash
# 依存関係のクリーンアップ
cargo clean
cargo build --release
```

### 2. User does not exist エラー（エラーコード4028）

```
Error: API key apply failed: USER_NOT_EXIST (4028) - User does not exist -
wallet must be registered on https://astros.ag first. Message: The user does not exist
```

**原因:**
使用しているSuiウォレットがAstros.agに登録されていません。

**解決策:**
1. https://astros.ag にアクセス
2. 使用するSui Walletを接続
3. アカウント登録を完了（新規登録またはサインイン）
4. 登録完了後、再度APIキー生成を試行

**確認方法:**
- Astros.agにアクセスし、ウォレット接続時にアカウント情報が表示されるか確認
- `.env`の`SUI_PRIVATE_KEY`が、登録したウォレットの秘密鍵であることを確認

### 3. 秘密鍵フォーマットエラー

```
Error: Failed to parse SUI_PRIVATE_KEY
```

**解決策:**
- bech32形式（suiprivkey1...）またはBase64形式を使用
- 余分な空白や改行を削除
- 正しいウォレットから Export したか確認

### 4. APIキー審査待ち

APIキーは生成直後は使用できません：
- 審査期間: 通常1-2営業日
- ステータス確認: `astros apikey list`
- 定期的に `astros apikey verify` で確認

### 5. Timestamp expired エラー

```bash
# サーバー時刻を使用（推奨）
astros apikey apply --use-server-time=true --label my-bot
```

### 6. 403 Forbidden エラー

以前のバージョンでは403 Forbiddenエラーが発生することがありました。現在のバージョンではブラウザライクなHTTPヘッダーを自動的に追加するため、この問題は解決されています。

もしまだ403エラーが発生する場合は：
- 最新バージョンを使用しているか確認
- VPN経由でアクセスしている場合は、無効化を試行
- ネットワーク環境によってはCloudFront/WAFがブロックしている可能性があります

## 次のステップ

1. **[API_KEY_GENERATION.md](./API_KEY_GENERATION.md)** - APIキー生成の詳細
2. **[ARCHITECTURE.md](./ARCHITECTURE.md)** - システムアーキテクチャ
3. **[../README.md](../README.md)** - プロジェクト概要と使い方

## サポート

問題が発生した場合：
- GitHub Issues: https://github.com/your-org/astros/issues
- Astros公式ドキュメント: https://naviprotocol.gitbook.io/astros
- Discord: https://discord.gg/astros
