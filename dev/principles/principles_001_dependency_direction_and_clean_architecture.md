001. principles_001 - 依存の向き固定とクリーンアーキテクチャの原理原則（Astros）

## 目的
本リポジトリの実装が「戦略と実行の密結合」に戻らないように、原理原則（不変条件）を dev/ に固定し、常に検証できる形にする。
この文書は実装ガイド（impl_guide）ではなく、プロジェクトの“守るべき制約”を列挙する。

## 用語
- Strategy: 取引機会を検出し、Intent を生成する層
- Intent: Strategy が出力する「何をしたいか」の宣言（要求）
- Executor: Intent を取引所仕様に合わせて実現する層（Normalize/Sign/Send/Confirm を含む）
- MarketSpec: 銘柄ごとの仕様差（tick/step/min/max 等）

注: `docs/API_KEY_GENERATION.md` 等に出てくる Sui の Intent（`[3,0,0]`）とは別概念。

## 原理原則（不変条件）
### P1: Strategy は Intent だけを出す
- Strategy は REST/WS/DB/署名/MarketSpec（tick/step/min/max）/ACK-WS確認フローを知らない
- Strategy は Intent の生成以外をしない（I/O を持たない）

### P2: Executor が取引所仕様差と運用フローを一元化する
- MarketSpec に基づく正規化（丸め、min/max、許容注文タイプ、fail-fast/snap 方針）は Executor の責務
- 冪等（clientOrderId 等）、リトライ、キャンセル、ACK と WS 確定を結ぶ確認フローは Executor の責務
- 「正規化」「確認フロー」が Strategy / examples / Store / State に漏れた時点で設計違反

### P3: 設定は“差し替え単位”で分離し、run が入口になる
- 運用で切り替えたい単位（app/profile/markets/universe/strategy/plan/risk/run）を分離する
- 実行モード切替は run の差し替え（参照差し替え）で行い、コード改変に寄せない
- 「何が正か」を明示し、暗黙のデフォルトやハードコードを増やさない

### P4: 依存の向きを固定する（層のルール）
層の定義（下ほど安定、上ほど可変）:
- Layer A: Foundation（純粋・副作用なし）
- Layer B: Adapters（外部I/O: REST/WS）
- Layer C: State/Store（状態・永続化・整合。勝手に発注しない）
- Layer D: Application（Strategy/Executor/Engine/CLI）

依存ルール:
- A は B/C/D に依存しない
- B は A にのみ依存してよい（業務判断をしない）
- C は A/B に依存してよいが、発注をしない
- D は B/C に依存してよいが、Strategy は I/O（B/C）を直接参照しない
- 発注の窓口は Executor に一本化する

### P5: raw-first（API 実装の前に raw 保存）
- API 関連実装は必ず raw 応答を保存し、目視確認してからモデル化する（AGENTS.md ルール）
- 例外を作らない（public/private/WS すべて）

### P6: フォールバック方針は明示（fail-closed）
- フォールバックや再送は暗黙で行わない（必ず config opt-in）
- 失敗は Err で返し、理由を明確にする
- 曖昧な状態は「成功扱い」にしない（再送/停止/再同期の判断は明示）

## 禁止事項（明確な NG）
- Strategy が `astros-rest` / `astros-ws` / `astros-store` / `astros-state` を直接参照する
- Strategy が MarketSpec を参照して tick/step/min/max の調整を行う
- examples が運用ロジック（確認フロー、正規化、戦略分岐）を持つ
- Executor 以外が直接発注 API を叩く
- 設定変更のためにコードを編集する前提の設計（固定値の埋め込み）

## 検証方法（継続的にチェックする観点）
### 1) 依存違反の検出（静的）
- Strategy クレート（導入後）に `astros-rest` 等の依存が入っていない
- `Cargo.toml` の依存追加が層ルールに反していない

### 2) I/O 侵入の検出（コード）
- Strategy 層で `reqwest`, `sqlx`, `tokio_tungstenite` 等の I/O 系 crate を使っていない
- Strategy 層で REST/WS/DB の型を参照していない

### 3) 実行責務の漏れ検出（設計）
- tick/step/min/max の丸め・最小量チェックが Executor 以外に存在しない
- ACK→WS確定の結合ロジックが Executor 以外に存在しない

### 4) 設定差し替えの検出（運用）
- 変更頻度の高い値（注文条件、監視対象、実行モード）が config 差し替えで変更できる

## 変更管理
- 本文書は“守るべき制約”の単一ソースとする
- 例外が必要な場合は、必ず理由と代替案を `dev/discussion/` に記録し、合意後に本書を更新する
