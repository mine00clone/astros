003. 公開マーケットデータのポーリング実装（impl_guide_003）

## 目的
- エンジンで public market data を定期取得し、events に記録する。

## 対象ファイル
- crates/astros-engine/src/lib.rs
- dev/status/status.md

## 実装タスク
- [x] `start_market_data_polling` を追加（pairs, interval）
- [x] config 連携（market_data セクション）
- [x] index/mark/ticker/trades/depth/kline/oi/funding を取得
- [x] store.store_event に保存（event_type を明示）
- [x] 進捗を `dev/status/status.md` に記録

## 注意点
- pairName は必須パラメータ。複数pairは呼び出し側ループで対応。
- エラーはログに残し、ポーリングは継続。
