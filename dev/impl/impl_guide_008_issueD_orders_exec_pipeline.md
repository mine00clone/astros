002. impl_guide_002_issueD - orders-exec 最小実装（Normalize → Send → Confirm）

## Goal
`astros-orders-exec` を「唯一の発注窓口」にし、以下を標準パイプラインとして固定する。
- Normalize: MarketSpec 参照で確定値に落とす（丸め/最小量/許容タイプ）
- Send: REST 送信（冪等キーを含む）
- Confirm: WS を正として確定（タイムアウト時の補助確認含む）

## Requirements（固定）
- Strategy は I/O を持たず Intent のみを出す
- MarketSpec の参照なしに実行しない（fail-fast）
- REST ACK は「受付」、WS の注文更新が「正」
- Confirm は ACK→WS確定の結合責務を `astros-orders-exec` に固定する

## Current（現状）
- `crates/astros-orders-exec/src/lib.rs` はプレースホルダー
- engine は WS Entrust を state/store に反映するが、Ack→WS確定を結ぶ確認フローは未実装（Ackはログのみ）

## Files（追加/変更）
- MODIFY: `crates/astros-orders-exec/src/lib.rs`
- ADD: `crates/astros-orders-exec/src/normalize.rs`
- ADD: `crates/astros-orders-exec/src/send.rs`
- ADD: `crates/astros-orders-exec/src/confirm.rs`
- ADD: `crates/astros-orders-exec/src/idempotency.rs`
- ADD: `crates/astros-orders-exec/src/types.rs`（executor 入出力）
- MODIFY: `crates/astros-engine/src/lib.rs`（executor loop の組み込みが必要なら）
- MODIFY: `crates/astros-ws/src/lib.rs`（必要なイベントの露出/購読）
- MODIFY: `crates/astros-rest/src/lib.rs`（補助確認APIが足りない場合の追加）
- MODIFY: `crates/astros-store/src/lib.rs`（Execution ログ保存）
- MODIFY: `crates/astros-types/src/*`（Intent/Execution/MarketSpec との整合）

## Interfaces（D層: astros-orders-exec）
### struct OrdersExecutor
- 依存:
  - REST client（B層）
  - WS event stream（B層; engine 経由で購読しても良い）
  - MarketSpecStore（C層素材）
  - Store/State（C層; Execution 記録や同定に使用）

### fn execute_intent(intent: Intent) -> Execution
- 処理:
  1) Normalize（MarketSpec 参照）
  2) Send（REST）
  3) Confirm（WS確定待ち + timeout fallback）
  4) Execution を保存

## Normalize（要点）
- 入力: Intent + MarketSpec
- 出力: NormalizedOrder（確定値; 取引所送信可能）
- ここで扱う:
  - tick/step 丸め
  - min/max qty/amount
  - 許容 order type / tif / post-only 等
  - fail-fast / snap の方針（設定から注入する前提）

## Confirm（ACK と WS確定の結合）
最低限の流れ:
1) REST送信（clientOrderId は必ず付与/強制）
2) ACK を Execution に記録
3) WS で clientOrderId または orderId で同定
4) WS の注文更新で NEW/TRADE/CANCELED/FILLED を観測して確定
5) タイムアウト時は補助確認（例: queryOrder / openOrders）を実施し、その結果も Execution に記録

## Checklist
- [ ] `astros-orders-exec` 以外が直接発注 API を叩かない
- [ ] MarketSpec 参照で Normalize される
- [ ] ACK と WS確定が Execution として結びつく
- [ ] タイムアウト時の補助確認が記録される
