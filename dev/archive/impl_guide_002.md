002. 公開マーケットデータ実装ガイド（REST market data）

## 目的
- 公開マーケットデータの型定義・REST取得・サンプル検証を整備する。
- pairName 必須パラメータを漏れなく扱う。

## ゴール
- 型定義（index/mark/ticker/trades/depth/kline/oi/funding）を追加
- astros-rest に public market data 取得メソッドを追加
- example で raw 取得→解析までの流れを確認
- 進捗は `dev/status/status.md` で管理

## 実装方針
- AGENTS.md の raw 取得ルールに従い、raw を保存してから型定義・パースを行う。
- pairName は必須パラメータとして明示し、複数pairへの対応は呼び出し側のループで扱う。

## 主要チェックリスト
- [x] raw 応答保存（public market data）
- [x] 型定義追加（astros-types）
- [x] REST クライアントに public market data メソッド追加
- [x] example 追加と検証

## 検証方法
- `cargo run -p astros-rest --example test_market_data`

## タスク一覧
- `dev/archive/impl/impl_guide_002_issue_market_data.md`
