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
- REST example: `cargo run -p astros-rest --example test_basic_functions`
  - Result: server time sync succeeded.
  - Balance/open orders/fill history/order history failed to deserialize because `data` returned `null` (serialization errors expected struct). Likely API returns `data: null` when empty.
- Unit tests:
  - `cargo test -p astros-state -p astros-store` => all tests passed.

## Notes
- `api_account` subscription previously failed with `symbol Invalid format` when using `USDT`; default now `USD` per config and pair list output.
- Lack of WS ACK/events may be normal if there are no account/order/position/trade updates during the test window.
- REST example may need to treat `data: null` as empty response (deserialize `Option<...>` or raw envelope).

