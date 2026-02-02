009. impl_guide_009_issueB - Normalize の fail-fast 化と暗黙補完排除

## Goal
正規化での暗黙デフォルトを排除し、MarketSpec/設定未確定のまま注文が通らないようにする。

## Background
- allow_* が未設定のとき true になる
- leverage/position_type/match_type が暗黙デフォルト補完
- quantity が step 丸めで 0 になり得る
- min_amount/max_amount が未使用

## Requirements
- allow_* 未設定は Err（明示が無いなら拒否）
- leverage は必須（未設定なら Err）
- position_type/match_type も明示を強制
- quantity が 0 になるケースは Err
- min_amount/max_amount を反映する

## Scope
- 正規化ロジックと MarketSpec の利用方針

## Files (対象/変更)
- MODIFY: `crates/astros-orders-exec/src/normalize.rs`
- MODIFY: `crates/astros-types/src/market_spec.rs`（必要なら型整理）
- MODIFY: `crates/astros-orders-exec/src/types.rs`
- MODIFY: `crates/astros-config/src/lib.rs`（execution 設定の追加）
- MODIFY: `config/default.toml`（execution 設定の明示）
- ADD: `crates/astros-orders-exec/tests/*`

## Tasks
- [x] allow_* を暗黙 true にせず、未設定は Err にする
- [x] leverage/position_type/match_type を明示必須にする
- [x] qty_step 丸め後の 0 quantity を検出して Err
- [x] min_amount/max_amount を適用する
- [x] execution 設定の注入パスを整備する（config 経由）
- [x] テスト追加（fail-fast, 0 quantity, min/max）

## Notes
- 明示が無い限り「拒否」がデフォルト
