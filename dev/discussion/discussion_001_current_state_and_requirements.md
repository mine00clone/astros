001. discussion_001 - 戦略/注文/設定/market仕様差に関する「現状」と「要望」の整理（Astros）

## このドキュメントの目的
本リポジトリの現状（実装・設定・運用フロー）と、ユーザー要望（要求・論点）を、第三者/別AIが誤解なく読める形で正確に列挙する。
この文書には方針提案や設計案（ディレクトリ構成案など）を含めない。

## ユーザー要望（要求・論点）
ユーザーが嫌う状況（他プロジェクトで発生した論点）:
- 単純な注文はできるが、「戦略」と「注文（実行）」のレイヤーが密結合している状態。
- そのようなアーキテクチャは好ましくない（疎結合・責務分離を求める）。

要求（ゼロベース要件）:
### A. 設定の分離（役割ごとに分けて差し替え可能にしたい）
- アプリ共通設定（環境、URL、DB、ログ、監視）
- 市場定義/仕様（tick/step/min/max、許容注文タイプ等）
- 監視対象（どの銘柄を見るか）
- 戦略定義（シグナル生成、条件、パラメータ）
- 注文計画/ルール（指値/成行、オフセット、段階、上限）
- リスク制約（最大建玉、最大注文回数、1注文上限、kill switch）
- 実行モード（dry-run / live、paper、許可フラグ）

### B. 「戦略」と「実行」を明確分離
- 戦略は「何をしたいか（Intent）」を生成する。
- 実行は「どうやって取引所制約に合わせて実現するか（Normalize/Sign/Send/Confirm）」を担う。

### C. market制約の吸収は Executor 側で一元化
- tick/step/min/max は銘柄ごとであり、戦略側に漏らしたくない。
- Executor が必ず正規化し、送信前に fail-fast または snap の方針を統一したい。

### D. 運用で必要な「状態」と「確認フロー」
- REST ACK と WS 確定（注文更新）を分けて扱いたい。
- openOrders は補助（スナップショット）であり、WS を正にするなら確認フローを標準化したい。
- raw 取得は開発用に留めず、運用時トラブルの再現にも使える形が望ましい。

## 現状（リポジトリの事実）
### リポジトリ構成（実物・詳細）
トップレベル（ディレクトリ/ファイルの実在）:
```
.
├── .claude/
├── .git/
├── config/
├── crates/
├── data/
├── dev/
├── docs/
├── monitoring/
├── scripts/
├── target/
├── tests/
├── .env
├── .env.example
├── .gitignore
├── AGENTS.md
├── CLAUDE.md
├── Cargo.lock
├── Cargo.toml
├── README.md
└── impl_guide_001.md
```

`config/`:
```
config/
├── README.md
├── default.toml
├── dev.toml
└── mainnet.toml
```

`crates/`（存在するクレート一覧）:
```
crates/
├── astros-apikey/
├── astros-balance/
├── astros-cli/
├── astros-config/
├── astros-engine/
├── astros-error/
├── astros-history/
├── astros-monitoring/
├── astros-orders/
├── astros-orders-exec/
├── astros-rest/
├── astros-signing/
├── astros-state/
├── astros-store/
├── astros-sui/
├── astros-types/
├── astros-ws/
└── crates/              # `crates/crates`（中身は未確認）
```

主要クレートのサブディレクトリ（実在）:
```
crates/astros-rest/
├── examples/
└── src/

crates/astros-ws/
├── examples/
└── src/

crates/astros-engine/
└── src/

crates/astros-config/
└── src/

crates/astros-types/
└── src/
```

`dev/`:
```
dev/
├── archive/
│   ├── impl_guide_002.md
│   ├── impl_guide_003.md
│   ├── impl_guide_004.md
│   ├── impl_guide_005.md
│   ├── impl_guide_006.md
│   ├── impl_guide_007.md
│   └── impl/            # 既存成果物の退避ディレクトリ
├── discussion/
│   └── discussion_001_current_state_and_requirements.md
├── impl/
├── planning/
└── status/
```

`docs/`:
```
docs/
├── 01_EndpointDetails.md
├── API_KEY_GENERATION.md
├── ARCHITECTURE.md
├── SETUP.md
└── reference.md
```

`scripts/`:
```
scripts/
├── apikey.sh
├── build.sh
├── check.sh
├── setup.sh
└── test.sh
```

`monitoring/`:
```
monitoring/
├── grafana/
└── prometheus/
```

`tests/`:
```
tests/
├── fixtures/            # 現時点では空（ファイルなし）
└── raw/                 # public market data の raw 応答が保存されている
```

`data/`:
```
data/                   # 現時点では空（ファイルなし）
```

`target/`:
```
target/
└── debug/
```

### 設定（config）の実態
- 設定ファイルは `config/default.toml`, `config/dev.toml`, `config/mainnet.toml` の3つが存在する。`config/` 配下に役割別サブディレクトリ（markets/plan/run 等）は存在しない。
- 設定ローダは `crates/astros-config/src/lib.rs` の `AstrosConfig::load(env)`。
  - 読み込みは `config/default.toml` → `config/{env}.toml` → `ASTROS__...` 環境変数（prefix `ASTROS`, separator `__`）の順で上書きされる。
  - `.env` は `dotenvy::dotenv()` で任意読み込みされる。
- `AstrosConfig` が持つセクションは `network/trading/db/ws/rest/reconcile/history/market_data/logging`（`crates/astros-config/src/lib.rs`）。
- `config/default.toml` には market_data polling の設定（`[market_data] enabled/pairs/interval_ms/...`）がある。

### 注文（order）の実態
- RESTクライアントは `crates/astros-rest/src/lib.rs` にあり、注文系メソッドが存在する:
  - `create_order(order: CreateOrderRequest)`
  - `batch_create_orders(orders: Vec<CreateOrderRequest>)`
  - `cancel_order(order_id: OrderId)`
  - `cancel_order_by_client_id(client_id: ClientOrderId)`
  - `batch_cancel(order_ids: Vec<OrderId>)`
  - `cancel_all(request: CancelAllRequest)`
- 注文リクエスト型 `CreateOrderRequest` は `crates/astros-types/src/orders.rs` に定義されている（pair/price/quantity/lever/is_long/is_market/position_type/match_type など）。

### raw 保存（API応答の生データ保存）の実態
- `tests/raw/` ディレクトリが存在し、REST の public market data の raw 応答が保存されている（例: `api_third_info_*` 系ファイル）。
- private 注文系の raw 保存用 example が存在する:
  - `crates/astros-rest/examples/capture_create_order.rs`（注文作成の raw 保存）
  - `crates/astros-rest/examples/capture_cancel_order.rs`（注文キャンセルの raw 保存）
  - `crates/astros-rest/examples/capture_private_queries.rs`（private query の raw 保存）
  - `crates/astros-rest/examples/capture_set_user_lever.rs`（レバ設定の raw 保存）

### engine / 状態 / ACK と WS の扱い
- `crates/astros-engine/src/lib.rs` は WS のイベントを受け、`WsEvent::Entrust` で注文状態（Filled/Canceled 等）へ反映し、DB に upsert/delete している。
- `WsEvent::Ack` は debug ログ出力のみで、ACK→確定を結ぶ確認フローとしての処理は実装されていない。
- `reconcile_state` および `reconciliation_loop` はプレースホルダーで、REST open orders と WS 状態の突合/補正は未実装。

### market 仕様差（tick/step/min 等）の実態
- tick/step/min/max のような market 制約を表す型・スナップショット・ストアは、`config/` と `crates/` の範囲で該当実装が見当たらない（少なくとも "tick/step/min" に相当するキー/型が存在しない）。

### 戦略/実行レイヤの実態
- 戦略（Intent 生成）や実行（Normalize/Sign/Send/Confirm）を担うレイヤは、明確な trait/モジュールとしては未実装。
- `crates/astros-orders/src/lib.rs` と `crates/astros-orders-exec/src/lib.rs` はプレースホルダー。

## 現状から言える「問題点」（事実ベース）
### 1) market 仕様差を吸収する場所が現状ない
- tick/step/min/max をどこで参照し、どこで正規化するかを担うコード/設定が存在しない。

### 2) 注文パラメータが example 側に固定されやすい
- `crates/astros-rest/examples/capture_create_order.rs` は `isLong/isMarket/matchType` を固定値として送信している（= 変更はコード修正になる）。

### 3) ACK と WS 確定の取り扱いが未標準化
- engine の `WsEvent::Ack` はログのみで、WS の注文更新（Entrust）と結合した「確認フロー」は未実装。

## 未決定事項（ユーザーが決める前提の論点）
- 設定分離（A）の具体的な切り方と、各設定ファイルの正の所在
- market仕様（tick/step/min/max 等）の入手方法・保存形式（スナップショット/キャッシュ/都度取得など）
- Executor 正規化の方針（fail-fast か snap か等）とその設定方法
- REST ACK と WS 確定を結ぶ「確認フロー」の仕様と責務配置
