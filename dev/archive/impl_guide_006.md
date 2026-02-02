006. Public WS購読実装ガイド

## 目的
- public WS の購読（kline/depth/trade）を SDK で扱えるようにする。

## ゴール
- Subscription に public variants を追加
- WsEvent で public イベントを型付きで配信
- raw capture で確認済みのフォーマットを前提に実装

## 実装方針
- raw 応答を元に最小限のパースを行う
- array / object 両対応で安全に受け取る

## チェックリスト
- [x] Subscription / WsEvent 拡張
- [x] handle_text_message に public event 追加
- [x] example 更新（timestamp 付与）
- [x] `dev/status/status.md` に記録

## タスク一覧
- `dev/archive/impl/impl_guide_006_issue_ws_public_subscribe.md`
