004. Private query raw capture（impl_guide_004）

## 目的
- private query の raw 応答を保存して仕様を確定する。

## 対象ファイル
- crates/astros-rest/examples/capture_private_queries.rs (新規)
- dev/status/status.md

## 実装タスク
- [x] capture example を追加
- [x] raw 応答ファイル生成（tests/raw）
- [x] 進捗を `dev/status/status.md` に記録

## 状況
- browser-like headers / Origin/Referer を付与して再実行 → 200 OK を確認。
- maker/earnings は system error、trade は空配列。

## 注意点
- pairName / contractPairId は必須パラメータとして明示
- APIKEY / signature をヘッダに付与
- Do not add parsing logic until raw capture is completed
