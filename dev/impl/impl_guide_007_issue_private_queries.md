007. Private query 型定義/REST実装（impl_guide_007）

## 目的
- private query の最小型定義と REST メソッドを追加。

## 対象ファイル
- crates/astros-types/src/private_queries.rs
- crates/astros-rest/src/lib.rs
- dev/status/status.md

## 実装タスク
- [x] UserLeverResponse の型定義
- [x] position/match/earnings の raw メソッド追加
- [x] 進捗を `dev/status/status.md` に記録

## 注意点
- maker earnings は system error のため型定義は保留

