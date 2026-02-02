001. Strategy/Order Separation - Current State Review (Astros)

## Purpose
This document summarizes the current repository state to evaluate whether strategy and order execution are tightly coupled, and to provide a shared baseline for future architectural decisions.

## Current State (Facts)
- There is no explicit strategy layer or plan/intent model implemented yet.
- Order creation appears only in REST example binaries; it is parameterized via env vars with fallback to config defaults.
- Market metadata (tick/step/min/max) is not modeled or cached; no normalization layer exists.
- Config is a single default + environment override model (no run profile / plan / risk separation).
- Execution-oriented crates are placeholders (e.g., astros-orders-exec).

## Evidence (Files)
- Config structure: `config/default.toml`, `config/dev.toml`, `config/mainnet.toml`
- Config loader: `crates/astros-config/src/lib.rs`
- Order capture example: `crates/astros-rest/examples/capture_create_order.rs`
  - Hardcoded matchType (post-only), isMarket, and isLong values
  - Uses `ASTROS_ORDER_*` env vars and falls back to `trading.pairs` / `trading.leverage`
- Architecture doc notes order execution as a future crate:
  - `docs/ARCHITECTURE.md` (astros-orders / astros-orders-exec listed as not implemented)

## Early Coupling Signals (Potential Risks)
- Order parameters are embedded in example logic (matchType/isMarket/isLong), which is effectively "strategy in code".
- Pair selection is tied to `trading.pairs` for both monitoring and order placement, which can blend intent and execution concerns.
- There is no explicit intent/plan boundary that would keep strategy agnostic of exchange constraints.

## Missing Abstractions (Gaps)
- Strategy intent model (what to do) vs executor model (how to do it)
- Market meta store (tick/step/min/max) and normalization policy (snap/reject)
- Run configuration that composes app/profile/plan/risk/strategy inputs
- Risk gate / kill switch separate from strategy logic

## Open Questions for Direction
1) Do we want to adopt a plan/intent/executor separation now, or defer until after base order flow is implemented?
2) Should market metadata be snapshot-based (config-driven) or fetched at startup?
3) How should run configs be structured to avoid scattering edits across multiple files?
4) Where should normalization policy live, and how do we expose it in config?

## Proposed Next Step (If We Proceed)
- Draft a discussion document that defines the target layering (Intent -> Gate -> Normalize -> Send -> Confirm) and config separation (app/profile/markets/plan/risk/run).
- Decide minimum Phase 1 scope (e.g., market snapshot + plan config + run config).
