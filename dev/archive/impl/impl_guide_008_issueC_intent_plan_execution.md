008. impl_guide_008_issueC - Intent / Plan / Execution モデルと永続化（最小）

## Goal
「戦略が Intent だけを出し、Executor が実行詳細を持つ」ために、
Intent/Plan/Execution をモデルとして分離し、最小限の永続化（再現性）を整備する。

## Requirements（固定）
- 戦略は Intent を出すだけ（I/O や market仕様差や確認フローを含めない）
- Execution は Executor の出力として、ACK/WS確定/フォールバック確認を記録できる

## Files（追加/変更）
- ADD: `crates/astros-types/src/intent.rs`
- ADD: `crates/astros-types/src/plan.rs`
- ADD: `crates/astros-types/src/execution.rs`
- MODIFY: `crates/astros-types/src/lib.rs`
- MODIFY: `crates/astros-store/src/lib.rs`（execution/intents の保存先を追加する場合）
- ADD: `crates/astros-store/migrations/`（sqlx migration を使う場合。現状の方式に合わせる）
- (OPTION) MODIFY: `crates/astros-state/src/lib.rs`（Execution の参照/キャッシュが必要な場合）

## Structures（A層: astros-types）
### Intent（戦略の出力）
- intent_id（UUID など; 方針は後で決める）
- pair（PairName）
- side（long/short または Direction）
- order_kind（market/limit 等の要求）
- price_spec（absolute / offset 等の要求表現）
- qty_spec（quantity / amount 等の要求表現）
- tif / post_only 等の要求（ただし取引所仕様差での正規化前）
- cancel_after 等の要求（確認フローは含めない）
- tags（戦略名、バージョン、任意メタ）

### Plan（Intentの束）
- plan_id
- intents: Vec<Intent>
- dependencies / grouping（段階発注や上限など。Phase 1 では最小でよい）

### Execution（Executorの出力・監査ログ）
- execution_id
- intent_id / plan_id 参照
- normalized_order（確定した値）
- rest_request / rest_ack（raw 参照 or 主要フィールド）
- ws_events（同定に使ったキー、状態遷移）
- fallback_rest_queries（タイムアウト時の補助確認）
- status（success/failed/timeout 等）
- timestamps

※ 具体フィールドは段階導入でよいが、少なくとも「ACK と WS確定を結ぶ」情報を欠落させない。

## Persistence（C層: astros-store）
最小で記録したいもの:
- Intent（いつ/何を要求したか）
- Execution（正規化結果、送信、ACK、WS確定、フォールバック確認）

## Checklist
- [x] Intent/Plan/Execution が別モデルとして存在する
- [x] Execution に ACK と WS確定を結ぶための情報が残る
- [x] 永続化により、運用時の再現性（何が起きたか追える）が上がる
