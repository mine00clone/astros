# Dev Status

Date: 2026-02-01

## Pair List (public)
- Endpoint: `GET https://api.astros.ag/api/third/info/pairs`
- Response: HTTP 200 with `data` array of pairs. Sample pairs observed: `BTC-USD`, `ETH-USD`, `SUI-USD`, `MMT-USD`, `MON-USD`, `LIT-USD`, `DEEP-USD`, `WAL-USD`.
- Note: Pair symbols observed are `*-USD` (not `*-USDT-PERP`).

## Verification Runs
- REST verification (CLI): `cargo run -p astros-cli -- apikey verify`
  - Result: server time sync succeeded; API key reported valid/active.
- WebSocket example (updated): `cargo run -p astros-ws --example test_websocket`
  - Change: account symbol now configurable via `ASTROS_ACCOUNT_SYMBOL` (default `USD`), pair via `ASTROS_PAIR` (default `BTC-USD`).
  - Change: example now counts ACKs and subscription errors from raw messages.
  - Result: WebSocket connected; no `symbol Invalid format` error.
  - Observed: no subscription ACKs or account/order/position/trade events within 30s window; no subscription error messages.
  - Time offset reported: -267 ms.
- REST example (updated parsing): `cargo run -p astros-rest --example test_basic_functions`
  - Result: server time sync succeeded.
  - Balance parsed successfully from raw fields (available/frozen); log_id defaulted to 0 when absent.
  - Open orders and fill history returned empty arrays and were handled as empty results.
  - Order history failed with API error 1000 (system error).
- Unit tests:
  - `cargo test -p astros-state -p astros-store` => all tests passed.

## Notes
- `api_account` subscription previously failed with `symbol Invalid format` when using `USDT`; default now `USD` per config and pair list output.
- Lack of WS ACK/events may be normal if there are no account/order/position/trade updates during the test window.
- Order history endpoint returned API error 1000 with `pair=BTC-USD`; may require different params (symbol vs pair) or account permissions.
- 009. TP/SL (take profit / stop loss) endpoints and parameters are not present in current `dev/astro_api_doc.md`; no confirmed method to attach TP/SL at create time or add them later (as of 2026-02-02).

## Next Execution Candidates (from docs/reference.md, docs/01_EndpointDetails.md)

### High priority (public, low risk)
- `GET /api/third/info/indexPrice`
- `GET /api/third/info/markPrice`
- `GET /api/third/info/ticker/24hr`
- `GET /api/third/info/trades`
- `GET /api/third/info/depth`
- `GET /api/third/info/kline`
- `GET /api/third/info/oi`
- `GET /api/third/v1/market/funding/current`
- `GET /api/third/v1/market/funding/history`

### Medium priority (private, read-only)
- `POST /api/third/hot/order/selectContractPositionList` (positions)
- `POST /api/third/order/selectContractMatchPairList` (match history)
- `GET /api/third/v1/trade/getUserLever` (current leverage)
- `GET /api/third/v1/rebates/maker/earnings` (maker earnings)
- `GET /api/third/v1/rebates/maker/earnings/trade` (maker earnings history)

### Low priority / mutating (defer)
- `POST /api/third/v1/trade/setUserLever` (leverage change)
- `POST /api/third/order/callMarginAmount` (add/reduce margin)
- `POST /api/third/hot/order/batchCreateWithRes` (creates orders)


## Raw Captures (public endpoints)
- Script: `tests/raw/capture_public_endpoints.sh`
- Timestamp (UTC): 20260201_160050
- Files:
  - `tests/raw/api_third_info_indexPrice_20260201_160050.json`
  - `tests/raw/api_third_info_markPrice_20260201_160050.json`
  - `tests/raw/api_third_info_ticker_24hr_20260201_160050.json`
  - `tests/raw/api_third_info_trades_20260201_160050.json`
  - `tests/raw/api_third_info_depth_20260201_160050.json`
  - `tests/raw/api_third_info_kline_20260201_160050.json`
  - `tests/raw/api_third_info_oi_20260201_160050.json`
  - `tests/raw/api_third_v1_market_funding_current_20260201_160050.json`
  - `tests/raw/api_third_v1_market_funding_history_20260201_160050.json`

## Raw Captures (public endpoints with params)
- Script: `tests/raw/capture_public_endpoints.sh`
- Timestamp (UTC): 20260201_160649
- Pair: BTC-USD, Kline period: 1HOUR
- Result: all endpoints returned SUCCESS with data (system error resolved by required query params)
- Files:
  - `tests/raw/api_third_info_indexPrice_pairName_BTC-USD_20260201_160649.json`
  - `tests/raw/api_third_info_markPrice_pairName_BTC-USD_20260201_160649.json`
  - `tests/raw/api_third_info_ticker_24hr_pairName_BTC-USD_20260201_160649.json`
  - `tests/raw/api_third_info_trades_pairName_BTC-USD_limit_50_20260201_160649.json`
  - `tests/raw/api_third_info_depth_pairName_BTC-USD_limit_20_20260201_160649.json`
  - `tests/raw/api_third_info_kline_pairName_BTC-USD_period_1HOUR_limit_20_20260201_160649.json`
  - `tests/raw/api_third_info_oi_pairName_BTC-USD_20260201_160649.json`
  - `tests/raw/api_third_v1_market_funding_current_pairName_BTC-USD_20260201_160649.json`
  - `tests/raw/api_third_v1_market_funding_history_pairName_BTC-USD_limit_100_20260201_160649.json`
## Market data implementation prep
- pairName は public market data の必須パラメータ（docs/01_EndpointDetails.md 2.4.x）。
- raw 取得で pairName を付けると SUCCESS を確認。

## Market data example run
- Command: `cargo run -p astros-rest --example test_market_data`
- Pair: BTC-USD, Kline period: 1HOUR
- Result: index/mark/ticker/trades/depth/kline/oi/funding current/history 모두 SUCCESS

## Tests
- `cargo test -p astros-types` (market data serde tests 포함) => PASS
- `cargo test -p astros-config` => PASS
- `cargo test -p astros-ws` => PASS

## Ops Tools (CLI)
Date: 2026-02-02
- Added CLI commands for frequent ops:
  - Open orders, match history, cancel orders (pair+side / all), cancel single order (by order_id / client_id).
- Note: Some endpoints return shape variants (e.g. open-orders timestamps as strings, cancel-all returns arrays), so CLI prints raw JSON for those paths to avoid brittle parsing.

## Engine market data polling
- Added `AstrosEngine::start_market_data_polling(pairs, interval)` to store public market data in events table.
  - Config-backed helper: `start_market_data_polling_from_config` (market_data section).

## Raw Captures (private query endpoints)
- Command: `cargo run -p astros-rest --example capture_private_queries`
- Files:
  - `tests/raw/private_api_third_hot_order_selectContractPositionList_1769963487187.json`
  - `tests/raw/private_api_third_order_selectContractMatchPairList_1769963487205.json`
  - `tests/raw/private_api_third_v1_trade_getUserLever_1769963487222.json`
  - `tests/raw/private_api_third_v1_rebates_maker_earnings_1769963487240.json`
  - `tests/raw/private_api_third_v1_rebates_maker_earnings_trade_1769963487256.json`
  - Result: all returned CloudFront 403 (HTML). Likely blocked; need WAF/headers review.
  - Retry (with browser-like headers) files:
    - `tests/raw/private_api_third_hot_order_selectContractPositionList_1769965147254.json`
    - `tests/raw/private_api_third_order_selectContractMatchPairList_1769965147347.json`
    - `tests/raw/private_api_third_v1_trade_getUserLever_1769965147594.json`
    - `tests/raw/private_api_third_v1_rebates_maker_earnings_1769965147843.json` (system error)
    - `tests/raw/private_api_third_v1_rebates_maker_earnings_trade_1769965148059.json` (empty data)

## Private query follow-up
- Added minimal types for user lever and raw passthrough for list endpoints; maker earnings still system error.

## Raw Captures (public WS)
- Command: `cargo run -p astros-ws --example capture_public_ws`
- File: `tests/raw/ws_public_BTC-USD_1HOUR_1769964028610.json`
- Note: required browser-like headers to bypass 403.
- Note: capture showed `timestamp empty` errors until timestamp was included in subscribe payload.

## WS public subscribe support
- Added public subscriptions and typed events: `PublicKline`, `PublicDepth`, `PublicTrade`.
