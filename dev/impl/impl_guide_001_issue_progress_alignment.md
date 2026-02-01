001. 実装進捗の整合（impl_guide_001）

## 目的
- 実装とドキュメントの差分をチェックリストで管理し、進捗を可視化する。

## 対象ファイル
- README.md
- docs/ARCHITECTURE.md
- dev/status.md
- crates/astros-engine/src/lib.rs

## 実装タスク

### ドキュメント整合
- [x] README の「完全実装」表現を修正
- [x] ARCHITECTURE に実装状況セクション追加
- [x] README から実装チェックの記載を移動（ガイド/タスクへ集約）

### WSイベント反映
- [x] Account: state/store 更新
- [x] Entrust: order state/store 更新
- [x] DealUser: raw 保存のみ（fill id 未確認）

### 未実装クレートのタスク整理
- [x] `astros-balance` 役割整理
- [x] `astros-orders` 役割整理
- [x] `astros-orders-exec` 役割整理
- [x] `astros-history` 役割整理
- [x] `astros-monitoring` 役割整理

### 検証
- [x] `cargo test -p astros-engine`
- [x] REST/WS example 実行結果を `dev/status.md` に反映
- [ ] order history の system error を raw 取得で調査
- [ ] WS ACK 未受信の原因調査（raw 取得）

## 影響範囲
- エンジンのWSイベント処理
- ドキュメントの実装状況表現

## 注意点
- API関連の追加実装は raw 応答保存が必須（AGENTS.md 参照）
- 設定は外部化し、ハードコード禁止

