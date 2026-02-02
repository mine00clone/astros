002. impl_guide_002_issueB - MarketSpec（market仕様差）raw取得→目視→スナップショット→ストア

## Goal
tick/step/min/max 等の market 仕様差を、戦略ではなく Executor 側の素材として確立する。
MarketSpec を raw 根拠から生成し、実行時に参照できるようにする。

## Requirements（固定）
- API 仕様の取り込みは必ず raw 応答を保存してから（AGENTS.md）
- MarketSpec は銘柄ごとに保持し、Executor は必ず参照して Normalize する前提にする

## Current（現状）
- `config/` と `crates/` の範囲で tick/step/min/max に相当するキー/型/ストアが存在しない
- public market data はあるが、仕様差（取引単位や最小量など）を表すモデルは未整備

## Files（追加/変更）
- ADD: `crates/astros-market/`（新設; MarketSpec + snapshot 管理）
- MODIFY: `Cargo.toml`（workspace に追加）
- ADD: `crates/astros-market/src/lib.rs`
- ADD: `crates/astros-types/src/market_spec.rs`（MarketSpec 型; 置き場所は A層）
- MODIFY: `crates/astros-types/src/lib.rs`（re-export）
- ADD: `crates/astros-rest/examples/capture_market_spec_public.rs`（public 仕様取得の raw capture）
- ADD: `crates/astros-rest/examples/capture_market_spec_private.rs`（private 仕様取得の raw capture; 取得可能なら）
- ADD: `scripts/refresh_markets_snapshot.sh`（raw→目視→生成の支援。生成は別バイナリでも可）
- ADD: `config/markets/`（スナップショット配置用; 初期は空でも可）
- ADD: `config/markets/snapshot.json`（生成物）
- ADD: `config/markets/README.md`（更新手順。内容は最小でよい）
- (OPTION) ADD: `data/markets_snapshot.json`（起動時更新/キャッシュを採用する場合）

## Structures（A層: astros-types）
### struct MarketSpec
- pair: PairName
- price_tick: (Decimal or rational representation)
- qty_step: (Decimal or rational representation)
- min_qty / max_qty（取得できる範囲で）
- min_amount / max_amount（取得できる範囲で）
- allowed_order_types / tif / post_only 等（取得できる範囲で）
- decimals（priceDecimal / tradeDecimal 等）
- source / updated_at（スナップショット根拠）

※ 実際のフィールドは raw を目視してから確定すること（先に決め打ちしない）。

## Interfaces（C層/素材: astros-market）
### trait MarketSpecStore
- fn get(&self, pair: &PairName) -> Result<MarketSpec>
- fn list(&self) -> Vec<PairName>

### Snapshot 読み取り
- config/markets/snapshot.json から読み取れること

## Raw Capture（必須手順）
1) public 仕様取得（例: `/api/third/info/pairs` が存在する想定だが、実際のレスポンスは raw 保存して確認する）
2) private 仕様取得（例: `tradeConfigList` 等。利用可否/認証要否を raw で確認する）
3) raw を目視し、MarketSpec に必要な最小フィールドを確定する
4) raw → snapshot.json への生成手順を固定する

## Checklist
- [ ] raw が保存され、目視できる
- [ ] snapshot.json を生成できる（再現可能な手順）
- [ ] MarketSpecStore で参照できる
- [ ] Executor が MarketSpec なしでは動けない前提が作れる（後続 IssueD）
