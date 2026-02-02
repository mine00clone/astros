010. impl_guide_010_issueA - run config で execution 設定必須化

## Goal
run config 経由の起動時に execution 設定が必ず明示されるようにし、
暗黙のデフォルト注入を排除する。

## Requirements
- run config の app 設定に `[execution]` が無ければ Err
- fallback_enabled を含む実行挙動は run 単位で明示する
- execution 未設定での起動を許容しない

## Scope
- RunConfigBundle / AstrosConfig のロード時検証
- 設定サンプル/ドキュメントの更新

## Files (対象/変更)
- MODIFY: `crates/astros-config/src/run_config.rs`
- MODIFY: `crates/astros-config/src/lib.rs`
- MODIFY: `config/default.toml`
- MODIFY: `config/README.md`（必要なら）
- ADD: `dev/archive/impl/impl_guide_010_issueA_run_execution_required.md`（本ファイル）

## Tasks
- [x] run config 読み込み時に execution セクションの存在を検証する
- [x] execution が欠落していれば Err で停止する
- [x] 既存の run/app サンプルを更新し、execution 設定を明示する

## Notes
- 暗黙補完は事故要因のため「明示」が原則
