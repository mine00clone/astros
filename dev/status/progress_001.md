001. 進捗整理（2026-02-02）

## 目的
- 「実装できていること / できていないこと」を、impl_guide と対応づけて一覧化する。
- 完了済みタスクリストは archive に移動し、参照パスを更新して迷子を防ぐ。

## 実装できていること（Done）
- 002: 公開マーケットデータ（REST market data）: `dev/archive/impl_guide_002.md`
- 003: エンジンの公開マーケットデータポーリング: `dev/archive/impl_guide_003.md`
- 004: Private Query raw capture（※ただし実行時に 403 が出る課題は残る）: `dev/archive/impl_guide_004.md`
- 005-006: Public WS raw capture + 購読の型付き配信: `dev/archive/impl_guide_005.md`, `dev/archive/impl_guide_006.md`
- 007: Private Query の最小型/RESTメソッド（※403課題は残る）: `dev/archive/impl_guide_007.md`
- 008:
  - MarketSpec snapshot（raw→目視→snapshot）: `dev/archive/impl/impl_guide_008_issueB_marketspec_snapshot.md`
  - Intent/Plan/Execution + 永続化の最小単位: `dev/archive/impl/impl_guide_008_issueC_intent_plan_execution.md`
  - orders-exec（Normalize→Send→Confirm）: `dev/archive/impl/impl_guide_008_issueD_orders_exec_pipeline.md`
  - examples と運用（CLI）の分離: `dev/archive/impl/impl_guide_008_issueF_examples_cli_separation.md`
- 009: フォールバック由来の誤発注リスク低減（Confirm/WS/状態整合 + Normalize fail-fast）: `impl_guide_009.md`
- 010: run config で execution 設定必須化（暗黙デフォルト注入の拒否）: `impl_guide_010.md`

## できていないこと（Open）
- 001: REST order history の system error 調査 / WS ACK 未受信の原因調査: `impl_guide_001.md`
- 008:
  - 依存ルール侵入防止の自動チェック（レビュー/CIのどちらか）: `dev/impl/impl_guide_008_issueA_dependency_rules.md`
  - plan/risk/strategy の差し替え導線（運用の変更を code edit から切り離す）: `dev/impl/impl_guide_008_issueE_run_config_layering.md`

## archive 更新（実施済み）
- 完了済みの issue-level タスクリストを `dev/archive/impl/` に移動し、親 impl_guide の参照パスを更新済み。

