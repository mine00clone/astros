008. planning_008 - 「依存の向きを固定」した戦略運用基盤の段階導入計画（Astros）

## 目的
戦略が「注文実行・取引所仕様・運用フロー（ACK/WS確定）」に触れて密結合が再発するのを防ぐため、
依存の向きを固定しつつ、段階的に運用可能な基盤へ移行する。

## 前提（ルール）
- 戦略は Intent のみを出す（REST/WS/DB/署名/market仕様差を知らない）
- Executor が取引所仕様差（tick/step/min/max 等）、正規化、冪等、確認フローを一元化する
- 設定は「差し替え単位」優先で分離し、run が参照を束ねる（実行モード切替 = 参照差し替え）
- API 実装は必ず raw 応答を保存してから（AGENTS.md の raw ルール）

## 現状（出発点の確認）
- config は `config/default.toml` + `config/{env}.toml` の merge が中心で、run/plan/risk/universe 等の差し替え単位が存在しない
- market 仕様差（tick/step/min/max 等）を表す MarketSpec の型/スナップショット/ストアが存在しない
- `astros-orders` / `astros-orders-exec` はプレースホルダー
- engine は WS Entrust を状態/DBへ反映するが、ACK→WS確定を結ぶ確認フローは未実装（Ackはログのみ）

## フェーズ計画（段階導入）
### Phase 0: 依存の向きの固定（ルール化・侵入防止）
- ゴール: 「どの層がどの層に依存して良いか」をドキュメント化し、依存追加の事故を防ぐ
- 成果物:
  - `impl_guide_008.md` と `dev/impl/impl_guide_008_issueA_dependency_rules.md`
  - 依存禁止のチェック方針（レビュー観点/CIでの最小チェック）

### Phase 1: MarketSpec（market仕様差）を “Executor側の素材” として確立
- ゴール: tick/step/min/max 等の MarketSpec を取得・保存・読み出しできる
- 成果物:
  - raw 取得（public/private）→ 保存（`tests/raw` または `data/raw`）→ 目視 → スナップショット生成の手順
  - MarketSpec の型とストア（読み取りインタフェース）

### Phase 2: orders-exec の最小実装（Normalize/Send/Confirm）
- ゴール: Executor が唯一の発注窓口になり、ACK→WS確定までを標準フローとして扱える
- 成果物:
  - Normalize（MarketSpec参照、丸め/最小注文量/許容注文タイプ）
  - Send（REST）
  - Confirm（WSで同定・状態更新 + timeout fallback の補助確認）
  - Execution ログ（永続化の最小単位）

### Phase 3: 設定分離（run が参照を束ねる）
- ゴール: 実行モード切替を「参照ファイル差し替え」で行える
- 成果物:
  - `config/run/` を入口に、profile/markets/universe/strategy/plan/risk を参照して合成するローダ
  - 既存 `default.toml + env.toml` は共存させ、移行期間を確保

### Phase 4: examples の役割整理（raw capture に限定）
- ゴール: examples に「運用ロジック」が入り込むのを防ぐ
- 成果物:
  - examples は raw capture / 疎通確認に限定
  - 運用系の注文実行は CLI（plan を読む）へ寄せる

## 主要リスク（事前に意識する点）
- 依存ルールが曖昧だと、便利関数・examples 経由で密結合が再発する
- MarketSpec の根拠 API が不明確なままモデル化すると、後で破壊的変更が起きる（raw → 目視 → 反映の順を徹底）
- ACK と WS 確定の対応付けが曖昧だと、運用時に「成功扱い」の判定が揺れる
- 設定分離の導入時に、既存の config merge 方式と混在して混乱しやすい（入口を run に固定して段階導入する）

## 検証（フェーズ共通の確認観点）
- 戦略コードが REST/WS/DB/署名/MarketSpec を参照していないこと
- Executor が MarketSpec 参照なしでは発注できないこと（fail-fast）
- REST ACK と WS 確定を区別し、WS（注文更新）を正として扱うこと
- raw の保存が運用でも再現に使えること（保存先・命名・秘匿方針）
