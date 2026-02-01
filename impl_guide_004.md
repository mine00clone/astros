004. Private Query Raw Capture ガイド

## 目的
- private query 系エンドポイントの raw 応答を保存し、仕様確認の土台を作る。

## ゴール
- 以下の raw 応答を保存
  - selectContractPositionList
  - selectContractMatchPairList
  - getUserLever
  - rebates/maker/earnings
  - rebates/maker/earnings/trade

## 実装方針
- AGENTS.md の raw 応答保存ルールに従う。
- 実行時に pairName / contractPairId を指定できるようにする。
- APIKEY と signature はヘッダで送信。

## 主要チェックリスト
- [ ] raw capture スクリプト追加
- [ ] raw 応答ファイル生成
- [ ] `dev/status/status.md` に記録

## タスク一覧
- `dev/impl/impl_guide_004_issue_private_raw.md`

