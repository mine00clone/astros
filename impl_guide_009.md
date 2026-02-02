009. フォールバック起因の誤発注リスク低減（Executor/WS/REST）

## 目的
フォールバックや暗黙のデフォルトによって「意図しない注文実行・想定外挙動」が起きる可能性を排除する。
特に、ACK/WS確定の確認フロー、正規化のデフォルト、WSイベントの欠落/誤解釈が引き金になる事故を最小化する。

## 背景（指示の意図）
「フォールバックで意図しない挙動になる可能性」が懸念点。
現状のエラー処理/フォールバック設計が、二重発注・誤状態遷移・過度の楽観的解釈を許す箇所が存在するため、
それらを発見し、設計レベルでの抑止策を明文化してから実装する。

## 発見事項（現状リスク）
- Confirm のフォールバック成功時に `TimedOut` 固定となり、上位が再送判断すると二重発注の温床になる
- WSの `Canceled/Expired` を `Confirmed` として扱い、成功解釈のズレが起きる可能性がある
- MarketSpec の `allow_*` が未設定時に true になり、禁止注文タイプが通る可能性
- leverage/position_type/match_type が暗黙にデフォルト補完される
- quantity の丸めで 0 になる可能性（min_qty 未設定時に弾かれない）
- WSの `data` 欠落時に `val` を流用して誤パースを試みる/失敗が黙殺される
- WSイベント転送失敗が無視され、Confirm がタイムアウト→フォールバックに流れやすい
- 残高の log_id 欠落時に 0 を採用し、順序保証が崩れる可能性

## 方針（このガイドで固定する意思決定）
### 1) executor の失敗は Err に統一
Ok の戻り値が「成功」と誤解される事故を防ぐため、失敗時は必ず Err。
理由が分かる形で Err を返す（原因が追える/監査可能）。

### 2) 注文形態/動作のデフォルトは「拒否」
post-only + 非GTC など仕様差で事故が起きやすい組み合わせは、明示的な指示がない限り Err。
例外は config opt-in とする（暗黙許可は禁止）。

### 3) 型で表現できるものは型で表現
戻り値が曖昧な API は型で表す（空配列/文字列で成功/失敗を誤解させない）。

### 4) OMS の不正遷移は Strict（Err + 停止/再同期）
不整合を「流さない」。Quarantine よりも事故回避を優先。

### 5) snapshot 空は即 Err（例外なし）
空の MarketSpec スナップショットからの注文は許さない。

### 6) leverage は明示を強制
デフォルト 1x を含む暗黙補完を禁止し、設定で明示する。

## 変更範囲（スコープ）
含む:
- Orders Executor（Normalize/Send/Confirm）
- WSイベント解釈・転送（executor 向け）
- RESTのフォールバック・補助確認の扱い
- 設定（デフォルト補完の排除）

含まない:
- 新しい注文タイプの追加
- Strategy ロジック変更
- 外部 API の仕様変更

## 実装方針（要約）
- Confirm は WS を正としつつ、タイムアウト時は「補助確認の結果」で状態を確定させる
- フォールバックは opt-in であり、暗黙の再送・暗黙の成功扱いをしない
- 正規化は fail-fast を基本とし、暗黙値の注入を禁止する
- WSパース失敗/欠落はエラーとして扱い、黙殺しない

## Verification（DoD）
- Confirm が `TimedOut` を成功扱いしない（再送の誤誘発を防ぐ）
- `Canceled/Expired` を成功と同一視しない（状態の型/分類が明確）
- allow_* や leverage 等の暗黙デフォルトを排除し、未設定時は Err
- 0 quantity の発注が発生しない（min/max/step が必ず守られる）
- WSパース失敗は可観測で、必要なら executor を止められる
- snapshot 空を許さない（MarketSpec 未取得のまま注文しない）

## Task Breakdown（親）
- Issue A: Confirm/フォールバックの厳格化（状態・Err 戻り・再送誘発の除去）
- Issue B: Normalize の暗黙補完排除（MarketSpec/数量/Leverage）
- Issue C: WSイベントの厳格パースと転送信頼性
- Issue D: 残高/状態のフォールバック整合（log_id/順序保証）

## タスクリスト
- `dev/archive/impl/impl_guide_009_issueA_confirm_fallback_strict.md`
- `dev/archive/impl/impl_guide_009_issueB_normalize_failfast.md`
- `dev/archive/impl/impl_guide_009_issueC_ws_event_strict.md`
- `dev/archive/impl/impl_guide_009_issueD_state_fallback_integrity.md`
