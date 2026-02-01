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

