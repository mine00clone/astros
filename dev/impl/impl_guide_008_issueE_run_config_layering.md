008. impl_guide_008_issueE - run を入口にした設定分離（差し替え単位の導入）

## Goal
設定変更が「ビルド/コード改変」に寄らないように、設定を差し替え単位で分離し、run が参照を束ねる入口になるようにする。

## Requirements（固定）
- run が他ファイルを参照して合成する（実行モード切替 = 参照差し替え）
- app/profile/universe/strategy/plan/risk/markets/run を分離する
- 既存 `default.toml + env.toml` の merge 方式は移行期間中は共存可能

## Current（現状）
- config は `config/default.toml` と `config/{env}.toml` の3ファイル構成（toml merge）
- run/plan/risk/universe などの差し替え単位は存在しない

## Files（追加/変更）
- ADD: `config/run/`
- ADD: `config/profiles/`
- ADD: `config/markets/`
- ADD: `config/universe/`
- ADD: `config/strategies/`
- ADD: `config/plans/`
- ADD: `config/risk/`
- ADD: `crates/astros-config/src/run_config.rs`
- MODIFY: `crates/astros-config/src/lib.rs`（run ロードの入口追加）
- (OPTION) MODIFY: `crates/astros-cli/src/main.rs`（`--run` で切り替える入口）

## Structures（A層: astros-config / astros-types）
### RunConfig（入口）
- mode: dry_run/paper/live
- requires_env: Option<String>（live 実行の許可フラグ）
- include:
  - app: path
  - profile: path
  - markets: path
  - universe: path
  - strategy: path
  - plan: path
  - risk: path

### Loader（合成）
- 相対パスは run.toml のディレクトリ基準で解決する
- エラーは「どのファイル/キーが欠けたか」を明示する

## Checklist
- [x] run を差し替えるだけで実行モード/参照設定が切り替わる
- [x] live 実行が許可フラグなしでは起動しない
- [ ] 注文条件の変更が code edit ではなく plan/strategy/risk の差し替えで可能になる導線ができる
