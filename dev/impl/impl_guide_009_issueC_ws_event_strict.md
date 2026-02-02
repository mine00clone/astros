009. impl_guide_009_issueC - WSイベントの厳格パースと転送信頼性

## Goal
WSイベントの欠落/誤パース/黙殺を排除し、Confirm が正しいイベントを受け取れるようにする。

## Background
- `data` 欠落時に `val` を流用して誤パースを試みる
- パース失敗が黙殺される（Result は Ok で流れる）
- executor へのイベント送信失敗が無視される

## Requirements
- `data` 欠落時はエラー扱い（Raw で保存・可観測化）
- Entrust などの重要イベントはパース失敗を明示的に通知する
- executor 転送失敗をエラーとして記録する（必要なら停止/再同期）

## Scope
- astros-ws のパース処理
- engine の executor event 転送

## Files (対象/変更)
- MODIFY: `crates/astros-ws/src/lib.rs`
- MODIFY: `crates/astros-engine/src/lib.rs`
- MODIFY: `crates/astros-types/src/websocket.rs`（必要なら）
- ADD: `crates/astros-ws/tests/*`

## Tasks
- [ ] `data` 欠落時の挙動を Err + Raw 保存に変更する
- [ ] 重要イベントのパース失敗は WsEvent::Error として通知する
- [ ] executor への送信失敗を検知し、ログ/メトリクス化する
- [ ] テスト追加（data 欠落、誤パース）

## Notes
- Confirm の信頼性を支える最小限の要件として扱う
