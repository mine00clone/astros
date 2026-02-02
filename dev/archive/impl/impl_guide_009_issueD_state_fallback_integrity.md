009. impl_guide_009_issueD - 状態/残高フォールバック整合性

## Goal
フォールバックや代替パースによる状態の巻き戻り・誤更新を防ぐ。

## Background
- 残高の log_id 欠落時に 0 を採用し、順序保証が崩れる
- 状態更新が不整合でも継続されうる

## Requirements
- log_id 欠落時は Err（または明示的な opt-in）
- 状態更新の順序保証を崩すデータは受け入れない

## Scope
- RESTの残高取得パースと state/store 反映

## Files (対象/変更)
- MODIFY: `crates/astros-rest/src/lib.rs`
- MODIFY: `crates/astros-state/src/lib.rs`
- MODIFY: `crates/astros-store/src/lib.rs`
- ADD: `crates/astros-rest/tests/*`

## Tasks
- [x] log_id 欠落時の挙動を Err に変更する
- [x] 順序保証を満たさない更新を拒否する
- [x] テスト追加（log_id 欠落、逆順更新）

## Notes
- 事故回避を優先し、暗黙補完はしない
