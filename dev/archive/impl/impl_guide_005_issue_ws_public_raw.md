005. Public WS raw capture（impl_guide_005）

## 目的
- public WS の raw 応答を保存して仕様を確定する。

## 対象ファイル
- crates/astros-ws/examples/capture_public_ws.rs
- dev/status/status.md

## 実装タスク
- [x] capture example を追加
- [x] raw 応答ファイル生成（tests/raw）
- [x] 進捗を `dev/status/status.md` に記録

## 注意点
- pair / period は必須パラメータ
- Do not add parsing logic until raw capture is completed
