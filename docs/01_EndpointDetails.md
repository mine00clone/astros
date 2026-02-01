01 Endpoint Details (Astro Perp v1.0.0)

Base URLs

- REST: https://api.astros.ag
- WebSocket: wss://api.astros.ag/api/market/ws

REST API

## 1.3.3 API Key

### 1.3.3.1 Create API Key

- Method: POST
- Path: /api/contract-sub-provider/user/apikey/apply
- Signature required: Yes (Sui personal message)
- Content-Type: application/json

Request params

| param_name  | type   | required | note                                         |
| ----------- | ------ | -------- | -------------------------------------------- |
| address     | String | Yes      | SUI wallet address                           |
| label       | String | Yes      | Label name (4-64 characters)                 |
| ipWhitelist | String | No       | IP whitelist (comma-separated)               |
| timestamp   | Long   | Yes      | ms timestamp (valid for 60 seconds)          |
| signature   | String | Yes      | Sui wallet signature (Base64)                |

### 1.3.3.2 View API Key

- Method: POST
- Path: /api/contract-sub-provider/user/apikey/list
- Signature required: Yes (Sui personal message)
- Content-Type: application/json

Request params

| param_name | type   | required | note                                |
| ---------- | ------ | -------- | ----------------------------------- |
| address    | String | Yes      | SUI wallet address                  |
| timestamp  | Long   | Yes      | ms timestamp (valid for 60 seconds) |
| signature  | String | Yes      | Sui wallet signature (Base64)       |

### 1.3.3.3 Delete API Key

- Method: POST
- Path: /api/contract-sub-provider/user/apikey/remove
- Signature required: Yes (Sui personal message)
- Content-Type: application/json

Request params

| param_name | type   | required | note                                |
| ---------- | ------ | -------- | ----------------------------------- |
| address    | String | Yes      | SUI wallet address                  |
| apiKey     | String | Yes      | API Key to remove                   |
| timestamp  | Long   | Yes      | ms timestamp (valid for 60 seconds) |
| signature  | String | Yes      | Sui wallet signature (Base64)       |

## 2.1 Order Operation 【Private Operation】

### 2.1.1 Create order

- Method: POST
- Path: /api/third/hot/order/create
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name   | param note                          | request type | required | data type      | schema |
| ------------- | ----------------------------------- | ------------ | -------- | -------------- | ------ |
| pairName      |                                     | query        | true     | string         |        |
| clientOrderId |                                     | query        | true     | string         |        |
| price         |                                     | query        | true     | string         |        |
| lever         |                                     | query        | true     | integer(int32) |        |
| isLong        |                                     | query        | true     | boolean        |        |
| isMarket      |                                     | query        | true     | boolean        |        |
| positionType  | 3 one-way isloate4 one-way cross    | query        | true     | integer(int32) |        |
| quantity      |                                     | query        | true     | string         |        |
| matchType     | 1 GTC ；2 IOC ；3 FOK ；4 POST\_ONLY ； | query        | true     | integer(int32) |        |
| timestamp     |                                     | query        | true     | string         |        |

### 2.1.2 Batch create orders

- Method: POST
- Path: /api/third/hot/order/batchCreate
- Signature required: Yes
- Content-Type: application/json

Request params

| param\_name | param note            | type | required | data type | schema |
| ----------- | --------------------- | ---- | -------- | --------- | ------ |
| orders      | order list （limit 20） |      | true     | array     |        |

order

| param\_name     | param note                          | type   | required | data type | schema |
| --------------- | ----------------------------------- | ------ | -------- | --------- | ------ |
| clientOrderId   |                                     |        | true     | string    |        |
| isLong          |                                     |        | true     | boolean   |        |
| isMarket        |                                     |        | true     | boolean   |        |
| lever           |                                     |        | true     | integer   |        |
| matchType       | 1 GTC ；2 IOC ；3 FOK ；4 POST\_ONLY ； |        | true     | integer   |        |
| pairName        |                                     |        | true     | string    |        |
| positionType    | 3 one-way isloate4 one-way cross    |        | true     | integer   |        |
| price           |                                     |        | false    | string    |        |
| quantity        |                                     |        | true     | string    |        |
| timestamp       |                                     |        | true     | string    |        |
| Accept-Language | zh-CN、en-US、                        | header | false    | string    |        |
| APIKEY          |                                     | header | true     | string    |        |
| signature       |                                     | header | true     | string    |        |

### 2.1.3 Cancel order

- Method: POST
- Path: /api/third/order/cancelEntrust
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note | type  | required | data type      | schema |
| ----------- | ---------- | ----- | -------- | -------------- | ------ |
| entrustId   |            | query | true     | integer(int64) |        |
| timestamp   |            | query | true     | string         |        |

### 2.1.4 Cancel order by client order id

- Method: POST
- Path: /api/third/order/cancelEntrustByCli
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name   | param note | type  | required | data type | schema |
| ------------- | ---------- | ----- | -------- | --------- | ------ |
| clientOrderId |            | query | true     | string    |        |
| timestamp     |            | query | true     | string    |        |

### 2.1.5 Batch Cancel orders

- Method: POST
- Path: /api/third/order/batchCancelEntrust
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note | type  | required | data type | schema  |
| ----------- | ---------- | ----- | -------- | --------- | ------- |
| entrustIds  |            | query | true     | array     | integer |
| timestamp   |            | query | true     | string    |         |

### 2.1.6 Batch Cancel orders with result

- Method: POST
- Path: /api/third/order/batchCancelWithRes
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note | type  | required | data type | schema  |
| ----------- | ---------- | ----- | -------- | --------- | ------- |
| entrustIds  |            | query | true     | array     | integer |
| timestamp   |            | query | true     | string    |         |

### 2.1.7 Cancel all orders by supported conditions

- Method: POST
- Path: /api/third/order/cancelAll
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note                                                                     | type  | required | data type | schema |
| ----------- | ------------------------------------------------------------------------------ | ----- | -------- | --------- | ------ |
| pairName    | for all pairs when not specified                                               | query | false    | string    |        |
| isLong      | 1. for all directions when not specified2. if specified, pairName is required. | query | false    | boolean   |        |
| timestamp   |                                                                                | query | true     | string    |        |

### 2.1.8 Batch create orders and return the results of each order

- Method: POST
- Path: /api/third/hot/order/batchCreateWithRes
- Signature required: Yes
- Content-Type: application/json

Request params

| param\_name | param note            | type | required | data type | schema |
| ----------- | --------------------- | ---- | -------- | --------- | ------ |
| orders      | order list （limit 20） |      | true     | array     |        |

order

| param\_name     | param note                          | type   | required | data type | schema |
| --------------- | ----------------------------------- | ------ | -------- | --------- | ------ |
| clientOrderId   |                                     |        | true     | string    |        |
| isLong          |                                     |        | true     | boolean   |        |
| isMarket        |                                     |        | true     | boolean   |        |
| lever           |                                     |        | true     | integer   |        |
| matchType       | 1 GTC ；2 IOC ；3 FOK ；4 POST\_ONLY ； |        | true     | integer   |        |
| pairName        |                                     |        | true     | string    |        |
| positionType    | 3 one-way isloate4 one-way cross    |        | true     | integer   |        |
| price           |                                     |        | false    | string    |        |
| quantity        |                                     |        | true     | string    |        |
| timestamp       |                                     |        | true     | string    |        |
| Accept-Language | zh-CN、en-US、                        | header | false    | string    |        |
| APIKEY          |                                     | header | true     | string    |        |
| signature       |                                     | header | true     | string    |        |

## 2.2 Position Operation 【private operation】

### 2.2.1 Add/reduce margin

- Method: POST
- Path: /api/third/order/callMarginAmount
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name  | param note            | type  | required | data type      | schema |
| ------------ | --------------------- | ----- | -------- | -------------- | ------ |
| positionId   |                       | query | true     | integer(int64) |        |
| call         | add-true;reduce-false | query | true     | boolean        |        |
| marginAmount |                       | query | true     | string         |        |
| timestamp    |                       | query | true     | string         |        |

## 2.3 Accounting, order, position and trading【private query】

### 2.3.1\[Account] Query account balance

- Method: POST
- Path: /api/third/hot/order/balance
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note | type  | required | data type | schema |
| ----------- | ---------- | ----- | -------- | --------- | ------ |
| symbol      |            | query | true     | string    |        |
| timestamp   |            | query | true     | string    |        |

### 2.3.2 \[order] Query current order list

- Method: POST
- Path: /api/third/order/selectContractCurrentEntrustList
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name    | param note | type  | required | data type      | schema |
| -------------- | ---------- | ----- | -------- | -------------- | ------ |
| pairName       |            | query | true     | string         |        |
| pageNo         |            | query | false    | integer(int64) |        |
| pageSize       | limit 100  | query | false    | integer(int64) |        |
| timestamp      |            | query | true     | string         |        |
| beginTimestamp |            | query | false    | integer(int64) |        |
| endTimestamp   |            | query | false    | integer(int64) |        |

### 2.3.3 \[order] Query order

- Method: POST
- Path: /api/third/order/queryOrder
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note | type  | required | data type      | schema |
| ----------- | ---------- | ----- | -------- | -------------- | ------ |
| entrustId   |            | query | true     | integer(int64) |        |
| timestamp   |            | query | true     | string         |        |

### 2.3.4 \[Trade] Query match result

- Method: POST
- Path: /api/third/order/selectContractMatchPairList
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note                                                                                                    | type  | required | data type      | schema |
| ----------- | ------------------------------------------------------------------------------------------------------------- | ----- | -------- | -------------- | ------ |
| pairName    |                                                                                                               | query | true     | string         |        |
| pageNo      |                                                                                                               | query | false    | integer(int64) |        |
| pageSize    |                                                                                                               | query | false    | integer(int64) |        |
| timestamp   |                                                                                                               | query | true     | string         |        |
| matchId     | Transaction ID (only orders prior to this matchId are returned, the most recent order is returned by default) | query | false    | Long           |        |

### 2.3.5 \[position] Query position list

- Method: POST
- Path: /api/third/hot/order/selectContractPositionList
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note                                    | type  | required | data type      | schema |
| ----------- | --------------------------------------------- | ----- | -------- | -------------- | ------ |
| pairName    | If empty, return all trading pair information | query | false    | string         |        |
| pageNo      |                                               | query | false    | integer(int64) |        |
| pageSize    | limit 100                                     | query | false    | integer(int64) |        |
| timestamp   |                                               | query | true     | string         |        |
|             |                                               |       |          |                |        |

### 2.3.6 \[Trade] Get Trade History

- Method: GET
- Path: /api/third/v1/trade/fillHistory
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note                                                                                                                                                                                | type  | required | data type | schema |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | -------- | --------- | ------ |
| pairName    |                                                                                                                                                                                           | query | true     | string    |        |
| timestamp   |                                                                                                                                                                                           | query | true     | string    |        |
| orderId     | Order ID                                                                                                                                                                                  | query | false    | Long      |        |
| beginTime   | Start timestampUnix timestamp in milliseconds format, e.g. 1725786165000(The maximum time span supported is a week. The default end time is a week if no value is set for the end time. ) | query | false    | Long      |        |
| endTime     | End timestampUnix timestamp in milliseconds format, e.g. 1725886180000                                                                                                                    | query | false    | Long      |        |
| idLe        | Pagination of data to return records earlier than the requested tradeId                                                                                                                   | query | false    | Long      |        |
| idGe        | Pagination of data to return records newer than the requested tradeId                                                                                                                     | query | false    | Long      |        |
| isAsc       | Sort. The default is `false(Desc)`                                                                                                                                                        | query | false    | boolean   |        |
| limit       | Number of results per request. The maximum is `100`; The default is `100`                                                                                                                 | query | false    | integer   |        |

### 2.3.7 \[Earning] Get Earning Trade History

- Method: GET
- Path: /api/third/v1/rebates/maker/earnings/trade
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note                                                                                                                                                                                | type  | required | data type | schema |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | -------- | --------- | ------ |
| pairName    |                                                                                                                                                                                           | query | true     | string    |        |
| timestamp   |                                                                                                                                                                                           | query | true     | string    |        |
| beginTime   | Start timestampUnix timestamp in milliseconds format, e.g. 1725786165000(The maximum time span supported is a week. The default end time is a week if no value is set for the end time. ) | query | false    | Long      |        |
| endTime     | End timestampUnix timestamp in milliseconds format, e.g. 1725886180000                                                                                                                    | query | false    | Long      |        |
| idLe        | Pagination of data to return records earlier than the requested tradeId                                                                                                                   | query | false    | Long      |        |
| limit       | Number of results per request. The maximum is `100`; The default is `100`                                                                                                                 | query | false    | integer   |        |

### 2.3.8 \[Earning] Get Earning Info

- Method: GET
- Path: /api/third/v1/rebates/maker/earnings
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded
- Note: the example request uses `/api/third/v1/rebates/maker/earningsInfo`; confirm which path is correct.

Request params

| param\_name | param note                                                                | type  | required | data type | schema |
| ----------- | ------------------------------------------------------------------------- | ----- | -------- | --------- | ------ |
| timestamp   |                                                                           | query | true     | string    |        |
| idLe        | Pagination of data to return records earlier than the requested id        | query | false    | Long      |        |
| limit       | Number of results per request. The maximum is `100`; The default is `100` | query | false    | integer   |        |

### 2.3.9 \[order] Query Order History

- Method: GET
- Path: /api/third/v1/orders/histories
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name   | param note                                                               | type  | required | data type | schema |
| ------------- | ------------------------------------------------------------------------ | ----- | -------- | --------- | ------ |
| timestamp     |                                                                          | query | true     | string    |        |
| symbol        | Contract Pair name                                                       | query | true     | long      |        |
| orderId       | Order ID                                                                 | query | false    | integer   |        |
| clientOrderId | Client Order ID                                                          | query | false    | string    |        |
| beginTime     | The start time of the time range                                         | query | false    | date      |        |
| endTime       | The end time of the time range                                           | query | false    | date      |        |
| idLe          | The start id of the id range                                             | query | false    | long      |        |
| idGe          | The end id of the id range                                               | query | false    | long      |        |
| sortByAsc     | Whether to sort in positive order by id. The default is `false`          | query | false    | boolean   |        |
| limit         | Number of results per request. The maximum is `100`; The default is `50` | query | false    | integer   |        |

### 2.3.10 \[Trade] Get User Leverage

- Method: GET
- Path: /api/third/v1/trade/getUserLever
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name    | param note       | type  | required | data type | schema |
| -------------- | ---------------- | ----- | -------- | --------- | ------ |
| timestamp      |                  | query | true     | string    |        |
| contractPairId | Contract Pair ID | query | true     | Long      |        |

### 2.3.11 \[account] Query Trade Config list

- Method: POST
- Path: /api/third/hot/order/tradeConfigList
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note | type  | required | data type | schema |
| ----------- | ---------- | ----- | -------- | --------- | ------ |
| timestamp   |            | query | true     | string    |        |

### 2.3.12 \[order] Query Tariff history

- Method: POST
- Path: /api/third/hot/order/selectContractTariffList
- Signature required: Yes
- Content-Type: application/x-www-form-urlencoded

Request params

| param\_name | param note                                    | type  | required | data type      | schema |
| ----------- | --------------------------------------------- | ----- | -------- | -------------- | ------ |
| pairName    | If empty, return all trading pair information | query | false    | string         |        |
| pageNo      |                                               | query | false    | integer(int64) |        |
| pageSize    | limit 100                                     | query | false    | integer(int64) |        |
| timestamp   |                                               | query | true     | string         |        |
|             |                                               |       |          |                |        |

## 2.4 Public Query

### 2.4.1 Query system time

- Method: GET
- Path: /api/third/info/time
- Signature required: No

Request params

| param\_name | param note | type | required | data type | schema |
| ----------- | ---------- | ---- | -------- | --------- | ------ |

### 2.4.2 Query current index price

- Method: GET
- Path: /api/third/info/indexPrice
- Signature required: No

Request params

| param\_name | param note | type  | required | data type | schema |
| ----------- | ---------- | ----- | -------- | --------- | ------ |
| pairName    |            | query | true     | string    |        |

### 2.4.3 Query the current mark price

- Method: GET
- Path: /api/third/info/markPrice
- Signature required: No

Request params

| param\_name | param note | type  | required | data type | schema |
| ----------- | ---------- | ----- | -------- | --------- | ------ |
| pairName    |            | query | true     | string    |        |

### 2.4.4 Query last trade

- Method: GET
- Path: /api/third/info/trades
- Signature required: No

Request params

| param\_name | param note | type  | required | data type      | schema |
| ----------- | ---------- | ----- | -------- | -------------- | ------ |
| pairName    |            | query | true     | string         |        |
| limit       | default 50 | query | false    | integer(int32) |        |

### 2.4.5 Get pair list

- Method: GET
- Path: /api/third/info/pairs
- Signature required: No

Request params

| param\_name | param note | type | required | data type | schema |
| ----------- | ---------- | ---- | -------- | --------- | ------ |

### 2.4.6 query the orderbook depth

- Method: GET
- Path: /api/third/info/depth
- Signature required: No

Request params

| param\_name | param note          | type  | required | data type      | schema |
| ----------- | ------------------- | ----- | -------- | -------------- | ------ |
| pairName    |                     | query | true     | string         |        |
| limit       | default 20 , max 50 | query | false    | integer(int32) |        |

### 2.4.7 Kline

- Method: GET
- Path: /api/third/info/kline
- Signature required: No

Request params

| param\_name | param note                                                                                             | type  | required | data type      | schema |
| ----------- | ------------------------------------------------------------------------------------------------------ | ----- | -------- | -------------- | ------ |
| pairName    |                                                                                                        | query | true     | string         |        |
| period      | "4HOUR""3MIN""8HOUR""12HOUR""1MONTH""15MIN""1MIN""5MIN""6HOUR""1WEEK""1DAY""3DAY""1HOUR""30MIN""2HOUR” | query | true     | string         |        |
| endTime     |                                                                                                        | query | false    | integer(int64) |        |
| limit       | default 20，max 100                                                                                     | query | false    | integer(int32) |        |

### 2.4.8 Get Historical Funding Rates

- Method: GET
- Path: /api/third/v1/market/funding/history
- Signature required: No

Request params

| param\_name | param note                                                                                                                                                                                | type  | required | data type | schema |
| ----------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- | -------- | --------- | ------ |
| pairName    | e.g. ETH-USD                                                                                                                                                                              | query | true     | string    |        |
| beginTime   | Start timestampUnix timestamp in milliseconds format, e.g. 1726041982000(The maximum time span supported is a week. The default end time is a week if no value is set for the end time. ) | query | false    | Long      |        |
| endTime     | End timestampUnix timestamp in milliseconds format, e.g. 1726473982000                                                                                                                    | query | false    | Long      |        |
| idLe        | Requests the content on the page before this ID (older data)                                                                                                                              | query | false    | Long      |        |
| limit       | Number of results per request. The maximum is `100`; The default is `100`                                                                                                                 | query | false    | Long      |        |

### 2.4.9 Get Current Funding Rate

- Method: GET
- Path: /api/third/v1/market/funding/current
- Signature required: No

Request params

| param\_name | param note   | type  | required | data type | schema |
| ----------- | ------------ | ----- | -------- | --------- | ------ |
| pairName    | e.g. ETH-USD | query | true     | string    |        |

### 2.4.10 query 24hr ticker

- Method: GET
- Path: /api/third/info/ticker/24hr
- Signature required: No

Request params

| param\_name | param note   | type  | required | data type | schema |
| ----------- | ------------ | ----- | -------- | --------- | ------ |
| pairName    | e.g. ETH-USD | query | true     | string    |        |

### 2.4.11 get open interest

- Method: GET
- Path: /api/third/info/oi
- Signature required: No

Request params

| param\_name | param note   | type  | required | data type | schema |
| ----------- | ------------ | ----- | -------- | --------- | ------ |
| pairName    | e.g. ETH-USD | query | true     | string    |        |
|             |              |       |          |           |        |

## 2.5 Trade Operation 【private operation】

### 2.5.1 Set User Lever

- Method: POST
- Path: /api/third/v1/trade/setUserLever
- Signature required: Yes

Request params

| param\_name    | param note                                                                                                                                                                            | type    | required | data type | schema |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------- | -------- | --------- | ------ |
| contractPairId | Contract Pair ID                                                                                                                                                                      | operate | true     | Long      |        |
| positionType   | Position type: 1. Individual individual position; 2. Sequential two-way positions; 3. One-way warehouse (warehouse by-warehouse); 4 Full warehouse one-way warehouse (Full warehouse) | operate | true     | Integer   |        |
| lever          | Leverage                                                                                                                                                                              | operate | true     | Integer   |        |

WebSocket

## Subscription basics

Base parameters (common to all WS subscriptions):

| name | type | required | detail |
| --- | --- | --- | --- |
| method | String | √ | SUBSCRIBE / UNSUBSCRIBE |
| apiKey | String | √ | API Key |
| signature | String | √ | HMAC signature (timestamp string) |
| event | String | √ | api_* event name |
| timestamp | Long | √ | ms |

## Events

### 3.3.1 account (api_account)

Request append params

| name   | type   | required | detail |
| ------ | ------ | -------- | ------ |
| symbol | String | √        |        |

Push data object

| name            | type   | required | detail                                                                                   |
| --------------- | ------ | -------- | ---------------------------------------------------------------------------------------- |
| availableAmount | String |          |                                                                                          |
| frozenAmount    | String |          |                                                                                          |
| logId           | Long   |          | Flow ID: determines the version. If the logId is small, the history balance is displayed |
| operateAmount   | String |          |                                                                                          |
| symbol          | String |          |                                                                                          |
| coinId          | Long   |          |                                                                                          |

### 3.3.2 order data (api_entrust)

Request append params

| name | type   | required | detail |
| ---- | ------ | -------- | ------ |
| pair | String | √        |        |

Push data object

| name             | type    | required | detail                                      |
| ---------------- | ------- | -------- | ------------------------------------------- |
| currentEntrustId | Long    |          | order id                                    |
| changeType       | String  |          | ENTRUST； NEW；TRADE； CANCELED                |
| dealQuantity     | String  |          |                                             |
| direction        | String  |          | LONG/SHORT                                  |
| lever            | Integer |          |                                             |
| price            | String  |          |                                             |
| quantity         | String  |          |                                             |
| symbol           | String  |          |                                             |
| nowDealQuantity  | String  |          |                                             |
| isClose          | Boolean |          | true/false                                  |
| contractPairId   | Long    |          |                                             |
| dealAmount       | String  |          |                                             |
| matchType        | Integer |          | 1 GTC ；2 IOC；3 FOK ；4 POST\_ONLY ；          |
| clientOrderId    | String  |          |                                             |
| isMarket         | Boolean |          | true/false                                  |
| feeCoin          | String  |          | fee currency (when the changeType is TRADE) |
| feeAmt           | String  |          | fee amount (when the changeType is TRADE)   |
| isTaker          | Boolean |          | true/false (when the changeType is TRADE)   |

### 3.3.3 position data (api_position)

Request append params

| name | type   | required | detail |
| ---- | ------ | -------- | ------ |
| pair | String | √        |        |

Push data object

| name              | type    | required | detail                                  |
| ----------------- | ------- | -------- | --------------------------------------- |
| changeType        | String  |          | NEW/ INCREASE/ CLOSE/LIQUIDATE/ REDUCE; |
| currentQuantity   | String  |          |                                         |
| direction         | String  |          | LONG/SHORT                              |
| operateQuantity   | String  |          |                                         |
| positionId        | Long    |          | ID                                      |
| symbol            | String  |          |                                         |
| canClosedQuantity | String  |          |                                         |
| contractPairId    | Long    |          |                                         |
| positionType      | Integer |          | 3 one-way isloate4 one-way cross        |
| openingPrice      | String  |          |                                         |
| marginAmount      | String  |          | Initial margin amount                   |
| marginCallAmount  | String  |          |                                         |

### 3.3.4 kline data (api_kline)

Request append params

| name   | type   | required | detail                                                   |
| ------ | ------ | -------- | -------------------------------------------------------- |
| pair   | String | √        |                                                          |
| period | String | √        | 1MIN,3MIN,5MIN,15MIN,30MIN,1HOUR,4HOUR,8HOUR,12HOUR,1DAY |

Push data object

| name           | type       | required | detail                                                    |
| -------------- | ---------- | -------- | --------------------------------------------------------- |
| amount         | BigDecimal |          | deal amount                                               |
| close          | BigDecimal |          | colse price                                               |
| count          | Integer    |          | deal count numbers                                        |
| hight          | BigDecimal |          | high price                                                |
| low            | BigDecimal |          | Low price                                                 |
| open           | BigDecimal |          | Open price                                                |
| period         | String     |          |                                                           |
| quantity       | BigDecimal |          | Deal qutities                                             |
| time           | Long       |          | Milliseconds: Owning time of the K-line post (start time) |
| contractPairId | Long       |          | pair ID                                                   |

### 3.3.5 order book (api_depth)

Request append params

| name | type   | required | detail |
| ---- | ------ | -------- | ------ |
| pair | String | √        |        |

Push data object

| name | type | required | detail |
| ---- | ---- | -------- | ------ |
| asks | List |          |        |
| bids | List |          |        |

asks:

| name     | type   | required | detail |
| -------- | ------ | -------- | ------ |
| price    | String |          |        |
| quantity | String |          |        |

bids:

| name     | type   | required | detail |
| -------- | ------ | -------- | ------ |
| price    | String |          |        |
| quantity | String |          |        |

### 3.3.6 trade data (api_trade)

Request append params

| name   | type   | required | detail                                                   |
| ------ | ------ | -------- | -------------------------------------------------------- |
| pair   | String | √        |                                                          |
| period | String | √        | 1MIN,3MIN,5MIN,15MIN,30MIN,1HOUR,4HOUR,8HOUR,12HOUR,1DAY |

Push data object

| name                | type       | required | detail     |
| ------------------- | ---------- | -------- | ---------- |
| contractMatchPairId | long       |          | ID         |
| pair                | String     |          |            |
| price               | BigDecimal |          |            |
| quantity            | BigDecimal |          |            |
| amount              | BigDecimal |          |            |
| isLong              | Boolean    |          | true/false |
| time                | String     |          |            |
| timestamp           | Long       |          |            |
| contractPairId      | Long       |          | pair ID    |

### 3.3.7 trade current (api_spot_deals)

Request append params

| name | type   | required | detail |
| ---- | ------ | -------- | ------ |
| pair | String | √        |        |

Push data object

| name                | type       | required | detail     |
| ------------------- | ---------- | -------- | ---------- |
| contractMatchPairId | long       |          | id         |
| pair                | String     |          |            |
| price               | BigDecimal |          |            |
| quantity            | BigDecimal |          |            |
| amount              | BigDecimal |          |            |
| isLong              | Boolean    |          | true/false |
| time                | String     |          |            |
| timestamp           | Long       |          |            |
| contractPairId      | Long       |          |            |

### 3.3.8 user trade immediately (api_deal_user)

Request append params

| name | type   | required | detail |
| ---- | ------ | -------- | ------ |
| pair | String | √        |        |
