008. impl_guide_008_issueF - examples（raw capture）と運用（CLI/plan）の分離

## Goal
examples に運用ロジック（注文パラメータ固定、確認フロー等）が入り込んで密結合するのを防ぐ。
examples は raw capture / 疎通確認に限定し、運用系の注文実行は CLI（plan を読む）へ寄せる。

## Current（現状）
- `crates/astros-rest/examples/capture_create_order.rs` は注文パラメータ（isLong/isMarket/matchType）を固定値で送っている
- raw 保存は examples ごとに実装されている（共通化されていない）

## Files（変更候補）
- MODIFY: `crates/astros-rest/examples/capture_create_order.rs`（raw capture 目的に限定する/固定パラメータを減らす）
- MODIFY: `crates/astros-rest/examples/capture_cancel_order.rs`
- MODIFY: `crates/astros-rest/examples/capture_private_queries.rs`
- MODIFY: `crates/astros-rest/examples/capture_set_user_lever.rs`
- ADD: `crates/astros-cli/src/commands/order_submit.rs`（plan 読み + executor 呼び出し）
- MODIFY: `crates/astros-cli/src/main.rs`
- (OPTION) ADD: raw 保存ユーティリティ（共通化クレート or モジュール）

## Checklist
- [x] examples が「raw 応答保存」と「疎通確認」に限定される
- [x] 運用で使う注文実行は CLI 経由（plan を読む）に寄る
- [x] 注文実行の確認フロー（ACK/WS確定）は Executor に閉じる
