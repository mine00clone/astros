# Config Directory

## Purpose
- Store environment-specific configuration for the trading system.
- Keep runtime behavior configurable without code changes.
- Provide safe defaults via `default.toml` and allow overrides via `dev.toml` or other env files.

## How to Write/Use Configs
- Base defaults live in `default.toml`.
- Environment configs (e.g., `dev.toml`) override the defaults.
- Load order (see `astros-config`): `default.toml` -> `{env}.toml` -> environment variables.
- Use `ASTROS_ENV=dev` (or other env name) to select the environment.
- Environment variable overrides use the `ASTROS__` prefix with `__` separators, for example:
  - `ASTROS_NETWORK__REST_BASE_URL=https://api.astros.ag`
  - `ASTROS_TRADING__POSITION_TYPE=4`
  - `ASTROS_EXECUTION__DEFAULT_LEVERAGE=1`

## Execution Settings (Required for run config)
- The `[execution]` section must be explicitly set when using run config.
- Missing execution settings should fail fast; do not rely on defaults.
- `execution.fallback_enabled` must be declared per run (no implicit enable).

## Files
- `default.toml`: Baseline configuration shared by all environments.
- `dev.toml`: Development overrides (intended for local testing).

## Impact / Risk Notes
- `trading.position_type` and `trading.leverage` directly affect order placement behavior.
- `execution.default_*` values and `execution.fallback_enabled` gate order execution behavior.
- `network.rest_base_url` and `network.ws_url` change the target endpoints.
- `db.path` changes which SQLite database is used.
- `rest.rate_limit_per_sec` and timeouts affect API throttling and retries.
- Misconfiguration can cause invalid order errors or unexpected live trading behavior.

## Operational Guidance
- Update configs carefully and keep diffs small.
- Avoid hardcoding runtime values in code; prefer config entries.
- When changing trading parameters, verify with a small order and log raw responses.
