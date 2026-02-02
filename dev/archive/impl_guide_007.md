007. Private Query 型定義/REST実装ガイド

## 目的
- private query の raw 応答を元に最小限の型とRESTメソッドを追加する。

## ゴール
- user lever の型定義
- position/match/earnings は raw を維持しつつ REST メソッド化
- 進捗を `dev/status/status.md` に記録

## 実装方針
- raw 応答で確認できた範囲のみ型定義
- 空配列のエンドポイントは JsonValue で保持

## チェックリスト
- [x] user lever 型定義
- [x] private query REST メソッド追加
- [x] `dev/status/status.md` に記録

## タスク一覧
- `dev/archive/impl/impl_guide_007_issue_private_queries.md`

## 開発ログ/注意点
- `setUserLever` は application/json ボディ送信 + JSON文字列署名が必須。URLクエリ署名や form-urlencoded 署名だと `system error` または `Signature verification failure` になった。
- 署名対象は「送信する JSON ボディの canonical JSON 文字列」。空白無し・キー順整列の文字列を HMAC-SHA256 で署名する必要がある。
- `positionType=4` の注文は、`setUserLever` が成功してクロスが有効になるまで `2310 The position margin mode is invalid` で失敗した。
