001. 実装状況整合ガイド（README/ARCHITECTUREと実装の差分解消）

## 目的
- ドキュメントと実装の差分を解消し、現在の実装状況を正しく管理する。
- 実装状況のチェックは README ではなく、ガイドとタスクリストで管理する。

## ゴール
- WS/REST/状態管理/永続化/CLI の実装済み範囲を明記。
- 未実装クレートと未完了フローを明示し、タスク管理を開始。
- 検証結果は `dev/status/status.md` とタスクリストで追跡。

## 実装方針
- 進捗はチェックリストで管理し、完了条件を明確にする。
- API 仕様は必ず raw 応答を保存してから解析する（AGENTS.md のルール厳守）。
- README は概要のみに留め、詳細は本ガイドと `dev/impl/` で管理する。

## 主要チェックリスト
- [x] README/ARCHITECTURE の「完全実装」表現を修正
- [x] WSイベント（Account/Entrust/DealUser）反映の実装
- [x] 未実装クレートのタスク化
- [ ] REST order history の system error 調査
- [ ] WS ACK未受信の原因調査

## 検証方法
- `cargo test -p astros-engine`
- REST/WS example の実行結果は `dev/status/status.md` に記録

## タスク一覧
- `dev/impl/impl_guide_001_issue_progress_alignment.md`

