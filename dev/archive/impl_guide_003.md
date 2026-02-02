003. エンジンの公開マーケットデータポーリング

## 目的
- エンジンから公開マーケットデータを定期取得し、イベントログに保存できるようにする。

## ゴール
- 指定した pairName 群を定期的に取得できる仕組みを追加
- 取得結果は events テーブルに保存
- 実行は明示的に呼び出す（デフォルト無効）

## 実装方針
- pairName は必須パラメータとして呼び出し側に明示させる
- 取得失敗はログに残し、ループは継続する
- 保存は store.store_event を利用（schema変更なし）

## 主要チェックリスト
- [x] エンジンに market data polling を追加
- [x] store_event への書き込み確認
- [x] 進捗を dev/status/status.md に記録

## タスク一覧
- `dev/archive/impl/impl_guide_003_issue_market_data_polling.md`
