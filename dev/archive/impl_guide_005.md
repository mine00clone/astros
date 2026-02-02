005. Public WS Raw Capture ガイド

## 目的
- WebSocket の public market data を raw で保存し、実装前の仕様確認を行う。

## ゴール
- api_kline / api_depth / api_trade の raw 応答を保存
- pair/period の必須パラメータを確認

## 実装方針
- raw 保存後にのみ型定義・パース実装を行う
- 受信メッセージはそのまま保存

## チェックリスト
- [x] capture example を追加
- [x] raw 応答ファイル生成
- [x] `dev/status/status.md` に記録

## タスク一覧
- `dev/archive/impl/impl_guide_005_issue_ws_public_raw.md`
