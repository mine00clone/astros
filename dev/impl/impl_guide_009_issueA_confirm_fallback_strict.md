009. impl_guide_009_issueA - Confirm/フォールバックの厳格化

## Goal
Confirm が「タイムアウト＝成功扱い」や「曖昧な成功」を返さないようにし、
フォールバック起因の二重発注・誤判定を防ぐ。

## Background
- fallback 成功時に `TimedOut` 固定（再送判断の誤誘発）
- WSの `Canceled/Expired` を `Confirmed` と同一扱い
- executor 失敗時の Err 統一方針が未徹底

## Requirements
- Confirm は WS/REST の結果に応じた状態を返す（`TimedOut` の濫用禁止）
- `Canceled/Expired/PartiallyFilled` を「成功」と同一視しない
- executor 失敗は Err で返し、理由を付与する
- フォールバックは明示的な opt-in（config）でのみ有効

## Scope
- OrdersExecutor の Confirm フローと ExecutionStatus 表現

## Files (対象/変更)
- MODIFY: `crates/astros-orders-exec/src/confirm.rs`
- MODIFY: `crates/astros-orders-exec/src/types.rs`
- MODIFY: `crates/astros-types/src/execution.rs`
- MODIFY: `crates/astros-types/src/orders.rs`（QueryOrderResponse → 状態マッピング）
- MODIFY: `crates/astros-store/src/lib.rs`（Execution 保存の整合）
- ADD: `crates/astros-orders-exec/tests/*`（確認フローテスト）

## Tasks
- [ ] Confirm の戻り値を「WS/REST の具体状態」に基づいて分類する
- [ ] `Canceled/Expired` を `Confirmed` と区別する状態表現を追加する
- [ ] fallback 成功時に `TimedOut` 固定しない（状態に基づいて決定）
- [ ] 失敗時は Err を返し、上位へ理由を伝える
- [ ] opt-in 設定が無い場合はフォールバックを無効化する
- [ ] テスト追加（WS確定/RESTフォールバック/タイムアウト）

## Notes
- 「OK=成功」の誤解を防ぐため、状態の命名は明示的にする
