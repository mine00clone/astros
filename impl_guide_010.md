010. run config で execution 設定を必須化する方針

## 目的
意図しないデフォルト注入を防ぐため、run config で execution 設定を明示的に要求する。
実行モードごとの安全境界（fallback可否、デフォルトleverge等）を run 単位で固定し、
暗黙の補完を禁止する。

## 背景（設計意図）
- execution 設定が app に埋没すると、run 切替時に意図しない挙動が混入する
- フォールバックやデフォルト注入は事故の主因になりうるため、明示が必要

## 方針
- run config の include で参照される app 設定に必ず `[execution]` を含める
- run config の読み込み時に execution セクション欠落を Err とする
- fallback を含む実行挙動は run 単位で明示する（暗黙で有効化しない）

## 実装範囲
- run config ローダで execution セクション必須化
- app 設定のスキーマ確認（execution 未設定での起動禁止）
- ドキュメント/サンプルの更新（run と app の明示）

## Verification（DoD）
- run config を使った起動で execution 設定が無い場合は Err
- execution の fallback_enabled が run 単位で明示される
- default_leverage 等の暗黙補完が実行経路に残っていない

## Task Breakdown（親）
- Issue A: run config で execution 設定必須化

## タスクリスト
- `dev/archive/impl/impl_guide_010_issueA_run_execution_required.md`
