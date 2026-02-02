001. MarketSpec Snapshot 更新手順

## 目的
MarketSpec（tick/step/min/max等）の raw 応答を保存し、目視確認後に snapshot を更新する。

## 手順
1) raw を取得する
   - Public: `cargo run -p astros-rest --example capture_market_spec_public`
   - Private: `cargo run -p astros-rest --example capture_market_spec_private`
2) `tests/raw/` に保存された JSON を目視で確認する
3) raw を根拠に `config/markets/snapshot.manual.json` を作成する
4) `scripts/refresh_markets_snapshot.sh` を実行して `snapshot.json` を更新する

## 注意
- raw を確認する前に MarketSpec を決め打ちしないこと
- snapshot は `MarketSpec` の配列、または `{ "specs": [...] }` 形式を許容する
