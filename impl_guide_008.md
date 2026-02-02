008. 依存の向きを固定した戦略運用基盤（Intent/Plan/Executor + MarketSpec + run config）

## 目的
戦略が「注文実行・取引所仕様差・運用フロー（ACK/WS確定）」に触れて密結合が再発するのを防ぐ。
そのために、依存の向きを固定し、Executor に実行責務を一元化し、設定を差し替え可能な単位で分離する。

## 固定する設計ルール（原則）
### 原則1: 戦略は Intent だけを出す
- 戦略は「何をしたいか（Intent）」のみを生成する
- 戦略は REST/WS/DB/署名/market仕様差（tick/step/min/max 等）を知らない

### 原則2: Executor が取引所仕様差を全部吸収する
- tick/step/min/max、許容注文タイプ、丸め、fail-fast、スナップショット採用、冪等、確認フロー（ACK/WS確定）は Executor の責務
- 仕様差が戦略側に漏れないように、一元化を崩さない

### 原則3: 設定は「差し替え単位」を最優先に設計する
- 変更頻度の高いものを同一ファイルに詰めない
- run が他の設定ファイルを参照して束ねる（実行モード切替 = 参照ファイル差し替え）
- どの設定が正か（app/profile/universe/strategy/plan/risk/markets/run）を明示する

## 依存レイヤ（クレート分割の方針）
このセクションは「誰が誰に依存して良いか」を固定するためのルールであり、例外を作らない。

### Layer A: Foundation（純粋・副作用なし）
対象:
- `astros-types`（Intent/Plan/Execution/MarketSpec/IDs 等のドメイン型を含める）
- `astros-error`
- `astros-signing`（HMAC 等）
- `astros-sui`（API key生成用 personal-message 署名）
- `astros-config`（読み取り・merge のみ。ネットワーク/DBに触れない）

ルール:
- A層は他層に依存しない

### Layer B: Adapters（外部I/O）
対象:
- `astros-rest`（HTTP API）
- `astros-ws`（WS購読・受信）
- （必要に応じて）raw 保存の共通化クレート

ルール:
- B層は A層に依存してよい
- B層は業務判断をしない（API呼び出しと型への変換、エラー返却まで）

### Layer C: State/Store（状態・永続化・正規化素材）
対象（既存/今後の整理対象）:
- `astros-store`（SQLite）
- `astros-state`（インメモリ状態）
- `astros-history`（fills/orders history の集約）
- `astros-balance`（残高の集約）
- `astros-market`（MarketSpec のスナップショット管理; 新設想定）

ルール:
- C層は集約・整合・永続化を行うが、勝手に注文を出さない

### Layer D: Application（戦略・計画・実行）
対象（既存/今後の整理対象）:
- `astros-orders-exec`（Normalize/Sign/Send/Confirm/Idempotency）
- `astros-engine`（ランタイム統合）
- `astros-cli`（操作・デバッグ）
- `crates/strategies/*`（新規導入する場合）

ルール:
- 戦略は A層 + Intent/Plan モデル（A層側に置く）以外に依存しない
- 実行は `astros-orders-exec` を唯一の窓口に集約する

## モデルの責務分離（Intent / Plan / Execution）
### Intent（戦略の出力）
- 「何をしたいか」を表す要求（例: 方向、対象、価格モード、TIF、期限など）
- Intent は矛盾していてもよい（Executor が弾く/正規化する）

### Plan（Intentの束＋依存関係）
- Intent を束ね、段階・上限・キャンセル条件などの関係を持てる単位

### Execution（Executorの出力・監査ログ）
- 正規化結果（確定した価格/数量）
- 送信した REST と ACK
- WS による確定イベント（状態遷移）
- タイムアウトやフォールバック確認の履歴

## MarketSpec（market仕様差）を Executor の素材として確立する
### 要求
- MarketSpec は「銘柄ごとの仕様差」を表す
- Executor は MarketSpec を参照して Normalize する（MarketSpec なしでは実行できない）

### raw → 目視 → モデル化（必須）
- public/private の仕様取得 API は、最初に raw を保存して目視確認してからモデル化する（AGENTS.md）

## ACK と WS確定を結ぶ「確認フロー」を Executor の標準責務にする
要求:
- REST ACK は「受付」、WS（注文更新）は「正」として扱う
- Confirm は WS のイベント待ち + timeout + 補助確認（REST）を含む
- これを戦略や examples が持たない

## 設定分離（run が参照を束ねる）
要求:
- app/profile/markets/universe/strategy/plan/risk/run の単位で分離
- run が参照を束ねる（mode、許可フラグ、参照ファイルパス）
- 現行 `default.toml + env.toml` 方式は移行期間中は共存可能

## Non-Goals（このガイドで “やらない” こと）
- Strategy DSL（条件ファイルによる戦略記述）
- ホットリロード
- 高度なテンプレエンジン（plan の変数/ループ等）

## Verification（DoD）
- 戦略コードが REST/WS/DB/署名/MarketSpec を参照していない
- Executor が MarketSpec 参照で Normalize し、送信前に fail-fast/snap 方針を適用する
- REST ACK と WS 確定を区別し、WS を正として Confirm できる
- 設定は run を入口に参照差し替えで切り替えられる（コード修正不要）
- raw 保存がルール通りに行われ、運用再現に使える

## Task Breakdown（親）
- Issue A: 依存レイヤのルール化（依存禁止の侵入防止、doc/CI観点）
- Issue B: MarketSpec（raw取得→目視→スナップショット→ストア）整備
- Issue C: Intent/Plan/Execution モデルと永続化の最小スキーマ
- Issue D: `astros-orders-exec` 最小実装（Normalize/Send/Confirm + ACK/WS結合）
- Issue E: 設定分離（run導入）とローダ実装
- Issue F: examples/scripts/CLI の役割整理（raw capture と運用の分離）

## タスクリスト
- `dev/impl/impl_guide_008_issueA_dependency_rules.md`
- `dev/archive/impl/impl_guide_008_issueB_marketspec_snapshot.md`
- `dev/archive/impl/impl_guide_008_issueC_intent_plan_execution.md`
- `dev/archive/impl/impl_guide_008_issueD_orders_exec_pipeline.md`
- `dev/impl/impl_guide_008_issueE_run_config_layering.md`
- `dev/archive/impl/impl_guide_008_issueF_examples_cli_separation.md`
