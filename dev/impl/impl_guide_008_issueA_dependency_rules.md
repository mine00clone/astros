002. impl_guide_002_issueA - 依存レイヤのルール化（侵入防止）

## Goal
「戦略が実行・取引所仕様・運用フローに触れて密結合する」再発を防ぐため、
クレート間の依存許可/禁止を明文化し、破られない運用（レビュー/CI）を用意する。

## Scope（対象）
- ドキュメント（依存ルールの単一ソース化）
- `Cargo.toml` の依存関係（意図しない依存を追加しない）
- 最小の自動チェック（CI での確認観点）

## Current（現状）
- クレートは多数存在するが、依存の向きのルールが明文化されていない。
- `examples/` や便利関数経由で依存が混線する余地がある。

## Files（追加/変更）
- MODIFY: `impl_guide_002.md`（依存ルールの定義）
- ADD: `dev/impl/impl_guide_002_issueA_dependency_rules.md`（本ファイル）
- (OPTION) MODIFY: `Cargo.toml`（workspace 依存関係の整理）
- (OPTION) ADD: `scripts/check_deps.sh`（依存違反の簡易検出）
- (OPTION) MODIFY: `scripts/check.sh`（上記の組み込み）

## Dependency Rules（固定するルール）
### Layer A: Foundation
- 対象: `astros-types`, `astros-error`, `astros-signing`, `astros-sui`, `astros-config`
- 禁止: A層が B/C/D 層に依存すること

### Layer B: Adapters
- 対象: `astros-rest`, `astros-ws`（必要に応じて raw 保存の共通化）
- 禁止: B層が D層（strategy/engine/executor）に依存すること

### Layer C: State/Store
- 対象: `astros-store`, `astros-state`, `astros-history`, `astros-balance`, `astros-market`（新設想定）
- 禁止: C層が「発注」を直接行うこと（B層へ直送する関数を持たない）

### Layer D: Application
- 対象: `astros-orders-exec`, `astros-engine`, `astros-cli`（+ strategy 群）
- ルール:
  - strategy は A層 + Intent/Plan モデル（A層側）以外に依存しない
  - 発注窓口は `astros-orders-exec` のみにする

## What to Enforce（侵入防止の具体）
### Review Checklist（レビューで必ず見る）
- strategy クレートが `astros-rest` / `astros-ws` / `astros-store` / `astros-state` / `astros-signing` の API を直接参照していない
- `astros-orders-exec` 以外が `create_order` 等の発注 API を直接叩いていない

### CI/Script（最小）
- `Cargo.toml` の依存に `astros-rest` 等が入ったら検知する（例: ripgrep ベース）

## Checklist
- [ ] 依存ルールが `impl_guide_002.md` に固定されている
- [ ] ルールが破られる変更を検知できる（レビュー/CIのどちらか）
- [ ] strategy が I/O（REST/WS/DB）に触れないことが機械的に確認できる
