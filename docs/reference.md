取得できました。以下がページ記載のエンドポイント一覧（REST/WS）と「できること」の整理です。

Base URLs

REST: https://api.astros.ag
WebSocket: wss://api.astros.ag/api/market/ws
REST API（エンドポイント一覧）

POST /api/contract-sub-provider/user/apikey/apply — API Key作成

POST /api/contract-sub-provider/user/apikey/list — API Key一覧

POST /api/contract-sub-provider/user/apikey/remove — API Key削除

POST /api/third/hot/order/create — 注文作成

POST /api/third/order/cancelEntrust — 注文キャンセル

POST /api/third/order/cancelEntrustByCli — clientOrderIdでキャンセル

POST /api/third/order/batchCancelEntrust — 一括キャンセル

POST /api/third/order/batchCancelWithRes — 結果付き一括キャンセル

POST /api/third/order/cancelAll — 条件指定で全キャンセル

POST /api/third/order/callMarginAmount — マージン追加/減少

POST /api/third/hot/order/balance — 残高取得

POST /api/third/order/selectContractCurrentEntrustList — 現在の注文一覧

POST /api/third/order/queryOrder — 注文照会

POST /api/third/order/selectContractMatchPairList — 約定履歴（match結果）

POST /api/third/hot/order/selectContractPositionList — ポジション一覧

GET /api/third/v1/trade/fillHistory — 取引履歴

GET /api/third/v1/rebates/maker/earnings/trade — Maker収益履歴

GET /api/third/v1/rebates/maker/earnings — Maker収益情報

GET /api/third/v1/orders/histories — 注文履歴

GET /api/third/v1/trade/getUserLever — ユーザーレバレッジ取得

POST /api/third/v1/trade/setUserLever — ユーザーレバレッジ設定

GET /api/third/info/time — サーバー時刻

GET /api/third/info/indexPrice — インデックス価格

GET /api/third/info/markPrice — マーク価格

GET /api/third/info/trades — 最新トレード

GET /api/third/info/pairs — 取引ペア一覧

GET /api/third/info/depth — 板情報（orderbook depth）

GET /api/third/info/kline — Kline

GET /api/third/v1/market/funding/history — Funding Rate履歴

GET /api/third/v1/market/funding/current — 現在のFunding Rate

GET /api/third/info/ticker/24hr — 24h ティッカー

GET /api/third/info/oi — OI（Open Interest）

WebSocket（イベント一覧）

api_account / api_account_res — アカウント情報
api_entrust / api_entrust_res — 注文（entrust）情報
api_position / api_position_res — ポジション情報
api_kline / api_kline_res — Kline
api_depth / api_depth_res — 板（order book）
api_trade / api_trade_res — トレード（複数）
api_spot_deals / api_spot_deals_res — 最新トレード
api_deal_user / api_deal_user_res — ユーザー約定即時通知
