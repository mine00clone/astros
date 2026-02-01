006. Public WS購読実装（impl_guide_006）

## 目的
- public WS の購読を SDK で型付きに扱う。

## 対象ファイル
- crates/astros-ws/src/lib.rs
- crates/astros-ws/examples/capture_public_ws.rs
- dev/status/status.md

## 実装タスク
- [x] Subscription / WsEvent 拡張
- [x] handle_text_message に public event 追加
- [x] example 更新（timestamp 付与）
- [x] 進捗を `dev/status/status.md` に記録

## 追加メモ
- raw では api_depth のデータのみ確認。api_kline/api_trade の data 取得は別途継続確認。
