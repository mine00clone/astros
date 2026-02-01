002. 公開マーケットデータ実装（impl_guide_002）

## 目的
- 公開マーケットデータの型定義・REST取得・サンプル検証を実装する。

## 対象ファイル
- crates/astros-types/src/market_data.rs (新規)
- crates/astros-types/src/lib.rs
- crates/astros-rest/src/lib.rs
- crates/astros-rest/examples/test_market_data.rs (新規)
- dev/status/status.md

## 実装タスク

### Raw 取得
- [x] public market data raw 応答保存（tests/raw）
- [x] raw の内容確認と型定義への反映

### 型定義（astros-types）
- [x] IndexPriceResponse
- [x] MarkPriceResponse
- [x] Ticker24hResponse
- [x] TradeItem（trades）
- [x] DepthResponse（bids/asks）
- [x] KlineItem
- [x] OpenInterestItem
- [x] FundingCurrent
- [x] FundingHistoryItem
- [x] serde デシリアライズの単体テスト追加

### REST メソッド（astros-rest）
- [x] get_index_price(pair_name)
- [x] get_mark_price(pair_name)
- [x] get_ticker_24hr(pair_name)
- [x] get_trades(pair_name, limit)
- [x] get_depth(pair_name, limit)
- [x] get_kline(pair_name, period, end_time, limit)
- [x] get_open_interest(pair_name)
- [x] get_funding_current(pair_name)
- [x] get_funding_history(pair_name, begin_time, end_time, id_le, limit)

### Example
- [x] `test_market_data` 追加
- [x] 実行結果を `dev/status/status.md` に記録

## 注意点
- pairName は必須パラメータとして扱い、呼び出し側に明示的に指定させる。
- 数値は string で返るため Decimal デシリアライズを使用する。
- raw を確認してから型を確定する。
