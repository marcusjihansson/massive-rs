use massive_sdk::MassiveClient;
use massive_sdk::models::stocks::TickersResponse;
use massive_sdk::{Paged, Pager};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path, query_param, query_param_is_missing},
};

#[tokio::test]
async fn stocks_ticker_returns_deserialized_data() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "abc",
            "results": {
                "ticker": "AAPL",
                "name": "Apple Inc.",
                "market": "stocks",
                "locale": "us",
                "active": true
            },
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let ticker = client.stocks().ticker("AAPL").await.unwrap();

    assert_eq!(ticker.ticker, "AAPL");
    assert_eq!(ticker.name, Some("Apple Inc.".to_string()));
}

#[tokio::test]
async fn stocks_ticker_handles_401() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/AAPL"))
        .respond_with(ResponseTemplate::new(401).set_body_string("Unauthorized"))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("bad-key", server.uri());
    let err = client.stocks().ticker("AAPL").await.unwrap_err();

    assert!(matches!(
        err,
        massive_sdk::error::MassiveError::Unauthorized
    ));
}

#[tokio::test]
async fn stocks_aggregates_handles_429() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(
            "/v2/aggs/ticker/AAPL/range/1/day/2024-01-01/2024-01-31",
        ))
        .respond_with(ResponseTemplate::new(429).set_body_string("Too Many Requests"))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let err = client
        .stocks()
        .aggregates("AAPL", 1, "day", "2024-01-01", "2024-01-31")
        .await
        .unwrap_err();

    assert!(matches!(err, massive_sdk::error::MassiveError::RateLimited));
}

#[tokio::test]
async fn stocks_all_tickers_follows_next_url() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("limit", "1000"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "next_url": format!("{}/v3/reference/tickers?cursor=page2", server.uri()),
            "request_id": "req1",
            "results": [
                { "ticker": "A", "name": "Agilent Technologies Inc.", "market": "stocks", "locale": "us", "active": true },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("cursor", "page2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "req2",
            "results": [
                { "ticker": "AA", "name": "Alcoa Corp", "market": "stocks", "locale": "us", "active": true },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let tickers = client.stocks().all_tickers().await.unwrap();

    assert_eq!(tickers.len(), 2);
    assert_eq!(tickers[0].ticker, "A");
    assert_eq!(tickers[1].ticker, "AA");
}

#[tokio::test]
async fn pager_walks_three_pages_and_collects_everything() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("cursor", "first"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/reference/tickers?cursor=second", server.uri()),
            "request_id": "r1",
            "results": [{ "ticker": "A", "name": "A", "market": "stocks", "locale": "us" }],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("cursor", "second"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/reference/tickers?cursor=third", server.uri()),
            "request_id": "r2",
            "results": [{ "ticker": "B", "name": "B", "market": "stocks", "locale": "us" }],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("cursor", "third"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r3",
            "results": [{ "ticker": "C", "name": "C", "market": "stocks", "locale": "us" }],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let mut pager = Pager::<TickersResponse>::new(
        &client,
        format!("{}/v3/reference/tickers?cursor=first", server.uri()),
    );

    let mut pages = 0;
    let mut collected = Vec::new();
    while let Some(items) = pager.next_page().await.unwrap() {
        pages += 1;
        collected.extend(items);
    }

    assert_eq!(pages, 3);
    assert_eq!(collected.len(), 3);
    assert_eq!(collected[0].ticker, "A");
    assert_eq!(collected[1].ticker, "B");
    assert_eq!(collected[2].ticker, "C");
    assert!(pager.exhausted());
    assert!(pager.next_page().await.unwrap().is_none());
}

#[tokio::test]
async fn pager_collect_helper_returns_all_items() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("cursor", "p1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/reference/tickers?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "ticker": "X", "name": "X", "market": "stocks", "locale": "us" },
                { "ticker": "Y", "name": "Y", "market": "stocks", "locale": "us" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [{ "ticker": "Z", "name": "Z", "market": "stocks", "locale": "us" }],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let pager = Pager::<TickersResponse>::new(
        &client,
        format!("{}/v3/reference/tickers?cursor=p1", server.uri()),
    );
    let all = pager.collect().await.unwrap();

    assert_eq!(all.len(), 3);
    assert_eq!(all[2].ticker, "Z");
}

#[tokio::test]
async fn pager_with_paged_trait_works_via_explicit_bound() {
    fn requires_paged<T: Paged>() {}
    requires_paged::<TickersResponse>();
}

#[tokio::test]
async fn stocks_exchanges_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/exchanges"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "req-ex",
            "results": [
                { "id": 1, "type": "exchange", "market": "stocks", "name": "NYSE", "code": "NYS" },
                { "id": 2, "type": "exchange", "market": "stocks", "name": "NASDAQ", "code": "NAS" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().exchanges().await.unwrap();
    let items = res.results.unwrap();

    assert_eq!(items.len(), 2);
    assert_eq!(items[0].name, "NYSE");
    assert_eq!(items[1].code.as_deref(), Some("NAS"));
}

#[tokio::test]
async fn stocks_market_holidays_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/market-holidays"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "req-h",
            "results": [
                { "date": "2024-12-25", "name": "Christmas", "status": "closed" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().market_holidays().await.unwrap();
    let items = res.results.unwrap();

    assert_eq!(items[0].name, "Christmas");
    assert_eq!(items[0].status, "closed");
}

#[tokio::test]
async fn stocks_market_status_returns_single_object() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/marketstatus/now"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "req-ms",
            "status": "OK",
            "results": {
                "market": "open",
                "server_time": "2024-06-18T13:30:00-04:00",
                "exchanges": { "1": "open", "2": "closed" },
                "currencies": { "crypto": "open", "fx": "open" }
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().market_status().await.unwrap();
    let status = res.results.unwrap();

    assert_eq!(status.market, "open");
    assert_eq!(status.exchanges.get("1").map(String::as_str), Some("open"));
}

#[tokio::test]
async fn stocks_condition_codes_filters_by_asset_class() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/conditions"))
        .and(query_param("asset_class", "stocks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "req-cc",
            "results": [
                { "id": 1, "asset_class": "stocks", "type": "trade", "name": "Regular" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().condition_codes("stocks").await.unwrap();
    let items = res.results.unwrap();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].name, "Regular");
    assert_eq!(items[0].asset_class.as_deref(), Some("stocks"));
}

#[tokio::test]
async fn stocks_daily_market_summary_returns_grouped_bars() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/aggs/grouped/locale/us/market/stocks/2024-06-17"))
        .and(query_param("adjusted", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "req-dms",
            "status": "OK",
            "results": [
                { "T": "AAPL", "o": 100.0, "c": 102.0, "h": 103.0, "l": 99.0, "v": 1000.0, "vw": 101.0, "t": 1718606400000_i64 },
                { "T": "MSFT", "o": 400.0, "c": 405.0, "h": 406.0, "l": 399.0, "v": 2000.0, "vw": 402.0, "t": 1718606400000_i64 },
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .daily_market_summary("2024-06-17")
        .await
        .unwrap();
    let bars = res.results.unwrap();

    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].ticker, "AAPL");
    assert_eq!(bars[1].close, Some(405.0));
}

#[tokio::test]
async fn stocks_daily_ticker_summary_returns_single_bar() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/open-close/AAPL/2024-06-17"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "req-dts",
            "status": "OK",
            "results": {
                "symbol": "AAPL",
                "date": "2024-06-17",
                "open": 100.0,
                "close": 102.0,
                "high": 103.0,
                "low": 99.0,
                "volume": 1000.0,
                "afterHours": 102.5,
                "preMarket": 99.5
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .daily_ticker_summary("AAPL", "2024-06-17")
        .await
        .unwrap();

    assert_eq!(res.results.symbol, "AAPL");
    assert_eq!(res.results.open, Some(100.0));
    assert_eq!(res.results.after_hours, Some(102.5));
    assert_eq!(res.results.pre_market, Some(99.5));
}

#[tokio::test]
async fn stocks_reference_dividends_paginates_and_collects() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/dividends"))
        .and(query_param("ticker", "AAPL"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/reference/dividends?ticker=AAPL&cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "declaration_date": "2024-02-01", "amount": 0.24, "frequency": 4, "dividend_type": "CD" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/dividends"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "ticker": "AAPL", "declaration_date": "2024-05-01", "amount": 0.25, "frequency": 4, "dividend_type": "CD" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .reference_dividends(Some("AAPL"), None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].amount, Some(0.24));
    assert_eq!(all[1].amount, Some(0.25));
}

#[tokio::test]
async fn stocks_dividends_uses_v1_path_and_shape() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/stocks/v1/dividends"))
        .and(query_param("ticker", "AAPL"))
        .and(query_param("ex_dividend_date.gte", "2024-01-01"))
        .and(query_param("distribution_type", "recurring"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "next_url": format!("{}/stocks/v1/dividends?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                {
                    "id": "abc",
                    "ticker": "AAPL",
                    "cash_amount": 0.26,
                    "currency": "USD",
                    "declaration_date": "2025-07-31",
                    "distribution_type": "recurring",
                    "ex_dividend_date": "2025-08-11",
                    "frequency": 4,
                    "historical_adjustment_factor": 0.997899,
                    "pay_date": "2025-08-14",
                    "record_date": "2025-08-11",
                    "split_adjusted_cash_amount": 0.26
                }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/stocks/v1/dividends"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r2",
            "results": [
                { "ticker": "AAPL", "cash_amount": 0.27, "ex_dividend_date": "2025-11-10", "frequency": 4 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .dividends(
            Some("AAPL"),
            Some("2024-01-01"),
            None,
            None,
            Some("recurring"),
            None,
            None,
        )
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].cash_amount, Some(0.26));
    assert_eq!(all[0].currency.as_deref(), Some("USD"));
    assert_eq!(all[0].distribution_type.as_deref(), Some("recurring"));
    assert_eq!(all[0].historical_adjustment_factor, Some(0.997899));
    assert_eq!(all[0].split_adjusted_cash_amount, Some(0.26));
    assert_eq!(all[1].cash_amount, Some(0.27));
}

#[tokio::test]
async fn stocks_reference_splits_returns_items() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/splits"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "execution_date": "2020-08-31", "split_from": 4.0, "split_to": 1.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .reference_splits(Some("AAPL"), None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].split_from, Some(4.0));
    assert_eq!(all[0].split_to, Some(1.0));
}

#[tokio::test]
async fn stocks_splits_uses_v1_path_and_shape() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/stocks/v1/splits"))
        .and(query_param("ticker", "AAPL"))
        .and(query_param("execution_date.gte", "2005-01-01"))
        .and(query_param("adjustment_type", "forward_split"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "next_url": format!("{}/stocks/v1/splits?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                {
                    "id": "split1",
                    "ticker": "AAPL",
                    "adjustment_type": "forward_split",
                    "execution_date": "2005-02-28",
                    "historical_adjustment_factor": 0.017857,
                    "split_from": 1,
                    "split_to": 2
                }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/stocks/v1/splits"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r2",
            "results": [
                { "ticker": "AAPL", "execution_date": "2020-08-31", "split_from": 4.0, "split_to": 1.0 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .splits(
            Some("AAPL"),
            Some("2005-01-01"),
            None,
            Some("forward_split"),
            None,
            None,
        )
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].adjustment_type.as_deref(), Some("forward_split"));
    assert_eq!(all[0].historical_adjustment_factor, Some(0.017857));
    assert_eq!(all[0].split_from, Some(1.0));
    assert_eq!(all[0].split_to, Some(2.0));
    assert_eq!(all[1].split_from, Some(4.0));
}

#[tokio::test]
async fn stocks_ticker_events_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/AAPL/events"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "name": "Symbol Change", "type": "ticker_change", "date": "2024-01-01" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().ticker_events("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].name.as_deref(), Some("Symbol Change"));
    assert_eq!(all[0].r#type.as_deref(), Some("ticker_change"));
}

#[tokio::test]
async fn stocks_ipos_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/ipos"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "NEW", "issuer_name": "NewCo", "listing_date": "2024-06-01", "ipo_status": "pending", "offer_price": 20.0, "currency": "USD" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().ipos(None, None, None).await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].ticker.as_deref(), Some("NEW"));
    assert_eq!(all[0].offer_price, Some(20.0));
}

#[tokio::test]
async fn stocks_ticker_types_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/types"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "r1",
            "results": [
                { "code": "CS", "description": "Common Stock", "asset_class": "stocks", "locale": "us" },
                { "code": "ETF", "description": "Exchange Traded Fund", "asset_class": "stocks", "locale": "us" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().ticker_types().await.unwrap();
    let items = res.results.unwrap();

    assert_eq!(items.len(), 2);
    assert_eq!(items[0].code.as_deref(), Some("CS"));
    assert_eq!(items[1].code.as_deref(), Some("ETF"));
}

#[tokio::test]
async fn stocks_related_tickers_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/related-companies/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "r1",
            "results": [
                { "ticker": "MSFT" },
                { "ticker": "GOOG" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().related_tickers("AAPL").await.unwrap();
    let items = res.results.unwrap();

    assert_eq!(items.len(), 2);
    assert_eq!(items[0].ticker.as_deref(), Some("MSFT"));
}

#[tokio::test]
async fn stocks_balance_sheets_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/financials/balance-sheets"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "fiscal_year": "2024", "fiscal_period": "Q1", "total_assets": 350000000000.0, "total_liabilities": 250000000000.0, "total_equity": 100000000000.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().balance_sheets("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].fiscal_year.as_deref(), Some("2024"));
    assert_eq!(all[0].total_assets, Some(350000000000.0));
}

#[tokio::test]
async fn stocks_cash_flow_statements_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/financials/cash-flow-statements"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "fiscal_year": "2024", "fiscal_period": "Q1", "net_cash_flow": 5000000000.0, "net_cash_flow_from_operating_activities": 30000000000.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().cash_flow_statements("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].net_cash_flow, Some(5000000000.0));
    assert_eq!(
        all[0].net_cash_flow_from_operating_activities,
        Some(30000000000.0)
    );
}

#[tokio::test]
async fn stocks_income_statements_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/financials/income-statements"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "fiscal_year": "2024", "fiscal_period": "Q1", "revenues": 100000000000.0, "net_income_loss": 25000000000.0, "basic_earnings_per_share": 1.5 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().income_statements("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].revenues, Some(100000000000.0));
    assert_eq!(all[0].basic_earnings_per_share, Some(1.5));
}

#[tokio::test]
async fn stocks_ratios_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/financials/ratios"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "fiscal_year": "2024", "fiscal_period": "Q1", "price_to_earnings": 30.5, "price_to_book": 50.2, "debt_to_equity": 2.5, "return_on_equity": 0.45 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().ratios("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].price_to_earnings, Some(30.5));
    assert_eq!(all[0].return_on_equity, Some(0.45));
}

#[tokio::test]
async fn stocks_float_returns_single_object() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/float/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "AAPL",
                "free_float": 15000000000.0,
                "free_float_percent": 0.98,
                "shares_outstanding": 15500000000.0
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().float("AAPL").await.unwrap();
    let f = res.results.unwrap();

    assert_eq!(f.ticker.as_deref(), Some("AAPL"));
    assert_eq!(f.free_float, Some(15000000000.0));
    assert_eq!(f.free_float_percent, Some(0.98));
}

#[tokio::test]
async fn stocks_short_interest_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/short-interest"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "settlement_date": "2024-06-14", "short_interest": 75000000.0, "avg_daily_volume": 50000000.0, "days_to_cover": 1.5 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().short_interest("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].short_interest, Some(75000000.0));
}

#[tokio::test]
async fn stocks_short_volume_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/short-volume"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "date": "2024-06-14", "short_volume": 10000000.0, "total_volume": 50000000.0, "short_volume_percent": 0.20 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().short_volume("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].short_volume_percent, Some(0.20));
}

#[tokio::test]
async fn stocks_sec_edgar_index_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/edgar"))
        .and(query_param("cik", "0000320193"))
        .and(query_param("form_type", "10-K"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "accession_number": "0000320193-23-000106", "form_type": "10-K", "ticker": "AAPL", "cik": "0000320193", "filing_date": "2023-11-03" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .sec_edgar_index(Some("0000320193"), Some("10-K"), None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].form_type.as_deref(), Some("10-K"));
    assert_eq!(
        all[0].accession_number.as_deref(),
        Some("0000320193-23-000106")
    );
}

#[tokio::test]
async fn stocks_ten_k_sections_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/reference/financials/10-K/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "filing_date": "2023-11-03", "section_type": "business", "content": "Apple Inc. designs, manufactures..." },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().ten_k_sections("AAPL").await.unwrap();
    let sections = res.results.unwrap();

    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].section_type.as_deref(), Some("business"));
    assert!(
        sections[0]
            .content
            .as_deref()
            .unwrap()
            .starts_with("Apple Inc.")
    );
}

#[tokio::test]
async fn stocks_eight_k_text_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/reference/financials/8-K"))
        .and(query_param("url", "https://www.sec.gov/Archives/edgar/data/320193/000032019323000106/0000320193-23-000106-index.htm"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "AAPL",
                "filing_date": "2023-11-03",
                "item_number": "2.02",
                "content": "On November 2, 2023, Apple Inc...."
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .eight_k_text("https://www.sec.gov/Archives/edgar/data/320193/000032019323000106/0000320193-23-000106-index.htm")
        .await
        .unwrap();
    let item = res.results.unwrap();

    assert_eq!(item.ticker.as_deref(), Some("AAPL"));
    assert_eq!(item.item_number.as_deref(), Some("2.02"));
}

#[tokio::test]
async fn stocks_form_3_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/insider-filings/form-3"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "filing_date": "2023-06-15", "form_type": "3", "insider_name": "Tim Cook", "insider_title": "CEO" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().form_3("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].insider_name.as_deref(), Some("Tim Cook"));
}

#[tokio::test]
async fn stocks_form_4_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/insider-filings/form-4"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "filing_date": "2024-04-01", "form_type": "4", "insider_name": "Tim Cook", "transaction_code": "S", "shares": 50000.0, "price_per_share": 175.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().form_4("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].transaction_code.as_deref(), Some("S"));
    assert_eq!(all[0].shares, Some(50000.0));
}

#[tokio::test]
async fn stocks_thirteen_f_filings_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/13F"))
        .and(query_param("cik", "0001350694"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "cik": "0001350694", "filer_name": "Berkshire Hathaway", "report_period": "2024-03-31", "holdings_count": 40, "total_value": 300000000000.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .thirteen_f_filings(Some("0001350694"))
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].filer_name.as_deref(), Some("Berkshire Hathaway"));
    assert_eq!(all[0].holdings_count, Some(40));
}

#[tokio::test]
async fn stocks_risk_factors_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/risk-factors"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "filing_date": "2023-11-03", "category": "Operational", "subcategory": "Supply Chain", "severity": "high", "description": "The Company is dependent on..." },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().risk_factors("AAPL").await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].category.as_deref(), Some("Operational"));
    assert_eq!(all[0].severity.as_deref(), Some("high"));
}

#[tokio::test]
async fn stocks_risk_categories_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/risk-factors/categories"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "id": "OP", "name": "Operational", "description": "Risks related to operations" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.stocks().risk_categories().await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].id.as_deref(), Some("OP"));
}

#[tokio::test]
async fn stocks_news_returns_articles() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/reference/news"))
        .and(query_param("ticker", "AAPL"))
        .and(query_param("order", "desc"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                {
                    "id": "abc123",
                    "publisher": { "name": "Reuters", "homepage_url": "https://reuters.com" },
                    "title": "Apple beats earnings",
                    "author": "Jane Doe",
                    "published_utc": "2024-05-02T13:30:00Z",
                    "article_url": "https://reuters.com/apple-q1",
                    "tickers": ["AAPL"],
                    "description": "Apple reported Q1 earnings...",
                    "keywords": ["earnings", "AAPL"],
                    "insights": [{ "sentiment": "positive", "reasoning": "Strong earnings beat", "ticker": "AAPL" }]
                },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let articles = client
        .stocks()
        .news(Some("AAPL"), None, None)
        .await
        .unwrap();

    assert_eq!(articles.len(), 1);
    assert_eq!(articles[0].title.as_deref(), Some("Apple beats earnings"));
    assert_eq!(
        articles[0]
            .publisher
            .as_ref()
            .and_then(|p| p.name.as_deref()),
        Some("Reuters")
    );
    let insights = articles[0].insights.as_ref().unwrap();
    assert_eq!(insights[0].sentiment.as_deref(), Some("positive"));
}

#[tokio::test]
async fn stocks_full_market_snapshot_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(
            "/v2/snapshot/locale/us/markets/stocks/tickers",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": [
                {
                    "ticker": "AAPL",
                    "day": { "change": 1.0, "change_percent": 0.5, "close": 200.0, "high": 202.0, "low": 199.0, "open": 200.0, "volume": 1000000.0, "vwap": 200.5 },
                    "last_quote": { "ask": 200.1, "ask_size": 100.0, "bid": 200.0, "bid_size": 200.0, "midpoint": 200.05 },
                    "last_trade": { "price": 200.0, "size": 100.0, "exchange": 4, "sip_timestamp": 1718606400000_i64 },
                    "prev_day": { "close": 199.0 }
                }
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().full_market_snapshot(None).await.unwrap();
    let snaps = res.results.unwrap();

    assert_eq!(snaps.len(), 1);
    assert_eq!(snaps[0].ticker.as_deref(), Some("AAPL"));
    let quote = snaps[0].last_quote.as_ref().unwrap();
    assert_eq!(quote.midpoint, Some(200.05));
}

#[tokio::test]
async fn stocks_ticker_snapshot_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/snapshot/locale/us/markets/stocks/tickers/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "AAPL",
                "day": { "change": 1.0, "change_percent": 0.5, "close": 200.0 },
                "last_quote": { "ask": 200.1, "bid": 200.0, "midpoint": 200.05 },
                "last_trade": { "price": 200.0, "size": 100.0 }
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().ticker_snapshot("AAPL").await.unwrap();
    let snap = res.results.unwrap();

    assert_eq!(snap.ticker.as_deref(), Some("AAPL"));
    assert_eq!(snap.day.as_ref().unwrap().close, Some(200.0));
}

#[tokio::test]
async fn stocks_top_market_movers_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/snapshot/locale/us/markets/stocks/gainers"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": [
                { "ticker": "AAPL", "price": 200.0, "todays_change": 5.0, "todays_change_percent": 2.5, "volume": 1000000.0 },
                { "ticker": "MSFT", "price": 410.0, "todays_change": 3.0, "todays_change_percent": 0.7, "volume": 500000.0 },
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().top_market_movers("gainers").await.unwrap();
    let movers = res.results.unwrap();

    assert_eq!(movers.len(), 2);
    assert_eq!(movers[0].ticker.as_deref(), Some("AAPL"));
    assert_eq!(movers[0].todays_change_percent, Some(2.5));
}

#[tokio::test]
async fn stocks_unified_snapshot_returns_combined_assets() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/snapshot"))
        .and(query_param("tickers.any_of", "AAPL,X:BTCUSD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": [
                { "ticker": "AAPL", "asset_class": "stocks", "market": "us", "locale": "us" },
                { "ticker": "X:BTCUSD", "asset_class": "crypto", "market": "us", "locale": "global" }
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .unified_snapshot(&["AAPL", "X:BTCUSD"])
        .await
        .unwrap();
    let entries = res.results.unwrap();

    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].asset_class.as_deref(), Some("stocks"));
    assert_eq!(entries[1].asset_class.as_deref(), Some("crypto"));
}

#[tokio::test]
async fn stocks_sma_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/sma/AAPL"))
        .and(query_param("timespan", "day"))
        .and(query_param("window", "20"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "url": "https://api.massive.com/v2/aggs/ticker/AAPL/range/1/day/...", "ticker": "AAPL" },
                "values": [
                    { "timestamp": 1718606400000_i64, "value": 200.5 }
                ]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .sma("AAPL", "day", 20, "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values.len(), 1);
    assert_eq!(r.values[0].value, Some(200.5));
}

#[tokio::test]
async fn stocks_ema_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/ema/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "AAPL" },
                "values": [
                    { "timestamp": 1718606400000_i64, "value": 199.7 }
                ]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .ema("AAPL", "day", 50, "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(199.7));
}

#[tokio::test]
async fn stocks_rsi_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/rsi/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "AAPL" },
                "values": [
                    { "timestamp": 1718606400000_i64, "value": 70.2 }
                ]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .rsi("AAPL", "day", 14, "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(70.2));
}

#[tokio::test]
async fn stocks_macd_returns_values_with_signal_and_histogram() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/macd/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "AAPL" },
                "values": [
                    { "timestamp": 1718606400000_i64, "value": 0.5, "signal": 0.3, "histogram": 0.2 }
                ]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .stocks()
        .macd("AAPL", "day", "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(0.5));
    assert_eq!(r.values[0].signal, Some(0.3));
    assert_eq!(r.values[0].histogram, Some(0.2));
}

#[tokio::test]
async fn stocks_last_trade_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/last/trade/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "T": "AAPL",
                "i": "abc123",
                "p": 200.5,
                "s": 100.0,
                "t": 1718606400000_i64,
                "x": 4,
                "c": [0]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().last_trade("AAPL").await.unwrap();
    let trade = res.results.unwrap();

    assert_eq!(trade.ticker.as_deref(), Some("AAPL"));
    assert_eq!(trade.p, Some(200.5));
}

#[tokio::test]
async fn stocks_last_quote_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/last/quote/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "T": "AAPL",
                "P": 200.1,
                "S": 100.0,
                "p": 200.0,
                "s": 200.0,
                "t": 1718606400000_i64
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.stocks().last_quote("AAPL").await.unwrap();
    let quote = res.results.unwrap();

    assert_eq!(quote.ticker.as_deref(), Some("AAPL"));
    assert_eq!(quote.ask_price, Some(200.1));
    assert_eq!(quote.bid_price, Some(200.0));
}

#[tokio::test]
async fn stocks_trades_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/trades/AAPL"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/trades/AAPL?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "T": "AAPL", "p": 200.0, "s": 100.0, "t": 1718606400000_i64, "x": 4 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/trades/AAPL"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "T": "AAPL", "p": 201.0, "s": 200.0, "t": 1718606401000_i64, "x": 4 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .trades("AAPL", None, None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].p, Some(200.0));
    assert_eq!(all[1].p, Some(201.0));
}

#[tokio::test]
async fn stocks_quotes_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/quotes/AAPL"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/quotes/AAPL?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "T": "AAPL", "P": 200.1, "p": 200.0, "s": 100.0, "S": 200.0, "t": 1718606400000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/quotes/AAPL"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "T": "AAPL", "P": 201.1, "p": 201.0, "s": 100.0, "S": 200.0, "t": 1718606401000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .stocks()
        .quotes("AAPL", None, None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[1].ask_price, Some(201.1));
}

#[tokio::test]
async fn crypto_market_status_returns_single_object() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/marketstatus/now"))
        .and(query_param("asset_class", "crypto"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "market": "open",
                "server_time": "2024-06-18T13:30:00Z",
                "exchanges": { "1": "open" },
                "currencies": {}
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.crypto().market_status().await.unwrap();
    let status = res.results.unwrap();

    assert_eq!(status.market, "open");
}

#[tokio::test]
async fn crypto_daily_market_summary_returns_grouped_bars() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/aggs/grouped/locale/global/market/crypto/2024-06-17"))
        .and(query_param("adjusted", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": [
                { "T": "X:BTCUSD", "o": 60000.0, "c": 65000.0, "h": 66000.0, "l": 59000.0, "v": 1000.0, "vw": 63000.0, "t": 1718606400000_i64 },
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .crypto()
        .daily_market_summary("2024-06-17")
        .await
        .unwrap();
    let bars = res.results.unwrap();

    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].ticker, "X:BTCUSD");
    assert_eq!(bars[0].close, Some(65000.0));
}

#[tokio::test]
async fn crypto_ticker_snapshot_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(
            "/v2/snapshot/locale/global/markets/crypto/tickers/X:BTCUSD",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "X:BTCUSD",
                "day": { "change": 1000.0, "change_percent": 1.5, "close": 65000.0 },
                "last_trade": { "price": 65000.0, "size": 0.1 }
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.crypto().ticker_snapshot("X:BTCUSD").await.unwrap();
    let snap = res.results.unwrap();

    assert_eq!(snap.ticker.as_deref(), Some("X:BTCUSD"));
    assert_eq!(snap.day.as_ref().unwrap().close, Some(65000.0));
}

#[tokio::test]
async fn crypto_sma_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/sma/X:BTCUSD"))
        .and(query_param("timespan", "day"))
        .and(query_param("window", "20"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "X:BTCUSD" },
                "values": [{ "timestamp": 1718606400000_i64, "value": 64500.0 }]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .crypto()
        .sma("X:BTCUSD", "day", 20, "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(64500.0));
}

#[tokio::test]
async fn crypto_last_trade_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/last/trade/crypto/X:BTCUSD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": { "T": "X:BTCUSD", "p": 65000.0, "s": 0.1, "t": 1718606400000_i64, "x": 1 }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.crypto().last_trade("X:BTCUSD").await.unwrap();
    let trade = res.results.unwrap();

    assert_eq!(trade.ticker.as_deref(), Some("X:BTCUSD"));
    assert_eq!(trade.p, Some(65000.0));
}

#[tokio::test]
async fn crypto_trades_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/trades/crypto/X:BTCUSD"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/trades/crypto/X:BTCUSD?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "T": "X:BTCUSD", "p": 65000.0, "s": 0.1, "t": 1718606400000_i64, "x": 1 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/trades/crypto/X:BTCUSD"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "T": "X:BTCUSD", "p": 65100.0, "s": 0.2, "t": 1718606401000_i64, "x": 1 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .crypto()
        .trades("X:BTCUSD", None, None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[1].p, Some(65100.0));
}

#[tokio::test]
async fn forex_market_status_returns_single_object() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/marketstatus/now"))
        .and(query_param("asset_class", "fx"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": { "market": "open", "currencies": { "fx": "open" } }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.forex().market_status().await.unwrap();
    let status = res.results.unwrap();

    assert_eq!(status.market, "open");
}

#[tokio::test]
async fn forex_daily_market_summary_returns_grouped_bars() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v2/aggs/grouped/locale/global/market/fx/2024-06-17"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": [
                { "T": "C:EURUSD", "o": 1.08, "c": 1.09, "h": 1.10, "l": 1.07, "v": 1000000.0, "vw": 1.085, "t": 1718606400000_i64 }
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .forex()
        .daily_market_summary("2024-06-17")
        .await
        .unwrap();
    let bars = res.results.unwrap();

    assert_eq!(bars.len(), 1);
    assert_eq!(bars[0].ticker, "C:EURUSD");
}

#[tokio::test]
async fn forex_ticker_snapshot_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path(
            "/v2/snapshot/locale/global/markets/forex/tickers/C:EURUSD",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "C:EURUSD",
                "day": { "change": 0.01, "change_percent": 0.9, "close": 1.09 },
                "last_quote": { "ask": 1.0905, "bid": 1.0900, "midpoint": 1.09025 }
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.forex().ticker_snapshot("C:EURUSD").await.unwrap();
    let snap = res.results.unwrap();

    assert_eq!(snap.ticker.as_deref(), Some("C:EURUSD"));
    let q = snap.last_quote.as_ref().unwrap();
    assert_eq!(q.midpoint, Some(1.09025));
}

#[tokio::test]
async fn forex_ema_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/ema/C:EURUSD"))
        .and(query_param("window", "12"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "C:EURUSD" },
                "values": [{ "timestamp": 1718606400000_i64, "value": 1.085 }]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .forex()
        .ema("C:EURUSD", "day", 12, "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(1.085));
}

#[tokio::test]
async fn forex_last_quote_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/last/quote/forex/C:EURUSD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": { "T": "C:EURUSD", "P": 1.0905, "S": 1000000.0, "p": 1.0900, "s": 1000000.0, "t": 1718606400000_i64 }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.forex().last_quote("C:EURUSD").await.unwrap();
    let q = res.results.unwrap();

    assert_eq!(q.ticker.as_deref(), Some("C:EURUSD"));
    assert_eq!(q.ask_price, Some(1.0905));
}

#[tokio::test]
async fn forex_quotes_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/quotes/forex/C:EURUSD"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/quotes/forex/C:EURUSD?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "T": "C:EURUSD", "P": 1.0905, "p": 1.0900, "s": 1000.0, "S": 1000.0, "t": 1718606400000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/quotes/forex/C:EURUSD"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "T": "C:EURUSD", "P": 1.0910, "p": 1.0905, "s": 1000.0, "S": 1000.0, "t": 1718606401000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .forex()
        .quotes("C:EURUSD", None, None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[1].ask_price, Some(1.0910));
}

#[tokio::test]
async fn indices_market_status_returns_single_object() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/marketstatus/now"))
        .and(query_param("asset_class", "indices"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": { "market": "open", "currencies": {} }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.indices().market_status().await.unwrap();
    let status = res.results.unwrap();

    assert_eq!(status.market, "open");
}

#[tokio::test]
async fn indices_snapshot_returns_combined() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/snapshot/indices"))
        .and(query_param("tickers.any_of", "I:SPX,I:NDX"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "I:SPX",
                "day": { "close": 5300.0, "change": 25.0, "change_percent": 0.47 }
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .indices()
        .snapshot(&["I:SPX", "I:NDX"])
        .await
        .unwrap();
    let snap = res.results.unwrap();

    assert_eq!(snap.ticker.as_deref(), Some("I:SPX"));
    assert_eq!(snap.day.as_ref().unwrap().close, Some(5300.0));
}

#[tokio::test]
async fn indices_macd_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/macd/I:SPX"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "I:SPX" },
                "values": [{ "timestamp": 1718606400000_i64, "value": 1.2, "signal": 0.8, "histogram": 0.4 }]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .indices()
        .macd("I:SPX", "day", "close", "2024-01-01", "2024-12-31")
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(1.2));
}

#[tokio::test]
async fn options_all_contracts_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/options/contracts"))
        .and(query_param("underlying_ticker", "AAPL"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/v3/reference/options/contracts?underlying_ticker=AAPL&cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "ticker": "O:AAPL240621C00150000", "underlying_ticker": "AAPL", "expiration_date": "2024-06-21", "contract_type": "call", "strike_price": 150.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/v3/reference/options/contracts"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "ticker": "O:AAPL240621P00150000", "underlying_ticker": "AAPL", "expiration_date": "2024-06-21", "contract_type": "put", "strike_price": 150.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .options()
        .all_contracts(Some("AAPL"), None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].ticker.as_deref(), Some("O:AAPL240621C00150000"));
    assert_eq!(all[1].contract_type.as_deref(), Some("put"));
}

#[tokio::test]
async fn options_market_status_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/marketstatus/now"))
        .and(query_param("asset_class", "options"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": { "market": "open" }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.options().market_status().await.unwrap();
    let status = res.results.unwrap();

    assert_eq!(status.market, "open");
}

#[tokio::test]
async fn options_contract_snapshot_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/snapshot/options/AAPL/O:AAPL240621C00150000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "break_even_price": 171.075,
                "details": {
                    "contract_type": "call",
                    "exercise_style": "american",
                    "expiration_date": "2023-06-16",
                    "shares_per_contract": 100,
                    "strike_price": 150,
                    "ticker": "O:AAPL230616C00150000"
                },
                "implied_volatility": 0.3048997097864957,
                "open_interest": 8921
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .options()
        .contract_snapshot("AAPL", "O:AAPL240621C00150000")
        .await
        .unwrap();
    let snap = res.results.unwrap();

    assert_eq!(snap.break_even_price, Some(171.075));
    assert_eq!(
        snap.details.as_ref().unwrap().ticker,
        "O:AAPL230616C00150000"
    );
    assert_eq!(snap.open_interest, Some(8921.0));
}

#[tokio::test]
async fn options_chain_applies_query_params() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/snapshot/options/AAPL"))
        .and(query_param("strike_price.gte", "100"))
        .and(query_param("expiration_date.gte", "2024-06-21"))
        .and(query_param("contract_type", "call"))
        .and(query_param("limit", "50"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": [
                {
                    "details": { "contract_type": "call", "strike_price": 150, "ticker": "O:AAPL240621C001500000" },
                    "implied_volatility": 0.3
                }
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .options()
        .chain(
            "AAPL",
            None,
            Some(100.0),
            None,
            None,
            Some("2024-06-21"),
            None,
            Some("call"),
            None,
            Some(50),
            None,
        )
        .await
        .unwrap();

    assert_eq!(res.results.unwrap().len(), 1);
}

#[tokio::test]
async fn options_rsi_returns_values() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/indicators/rsi/O:AAPL240621C00150000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "status": "OK",
            "results": {
                "underlying": { "ticker": "O:AAPL240621C00150000" },
                "values": [{ "timestamp": 1718606400000_i64, "value": 60.0 }]
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client
        .options()
        .rsi(
            "O:AAPL240621C00150000",
            "day",
            14,
            "close",
            "2024-01-01",
            "2024-12-31",
        )
        .await
        .unwrap();
    let r = res.results.unwrap();

    assert_eq!(r.values[0].value, Some(60.0));
}

#[tokio::test]
async fn futures_products_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/products"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "code": "ES", "name": "E-mini S&P 500", "exchange": "CME", "asset_class": "equity_index" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client.futures().products(None).await.unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].code.as_deref(), Some("ES"));
}

#[tokio::test]
async fn futures_contracts_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/contracts"))
        .and(query_param("product_code", "ES"))
        .and(query_param("active", "true"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "ESZ24", "product_code": "ES", "expiration_date": "2024-12-20", "name": "E-mini S&P 500 Dec 2024", "exchange": "CME", "multiplier": 50.0 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .futures()
        .contracts(Some("ES"), Some(true))
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].ticker.as_deref(), Some("ESZ24"));
    assert_eq!(all[0].multiplier, Some(50.0));
}

#[tokio::test]
async fn futures_market_status_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/marketstatus"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": { "market": "open", "server_time": "2024-06-18T13:30:00Z" }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.futures().market_status(None).await.unwrap();
    let status = res.results.unwrap();

    assert_eq!(status.market.as_deref(), Some("open"));
}

#[tokio::test]
async fn futures_contract_snapshot_returns_single() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/snapshot/ESZ24"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": {
                "ticker": "ESZ24",
                "day": { "close": 5300.0, "change": 10.0, "change_percent": 0.19, "volume": 1000000.0 },
                "last_trade": { "price": 5300.0, "size": 1.0, "exchange": 1 },
                "settlement_price": 5290.0
            }
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.futures().contract_snapshot("ESZ24").await.unwrap();
    let snap = res.results.unwrap();

    assert_eq!(snap.ticker.as_deref(), Some("ESZ24"));
    assert_eq!(snap.settlement_price, Some(5290.0));
    assert_eq!(snap.day.as_ref().unwrap().close, Some(5300.0));
}

#[tokio::test]
async fn futures_snapshots_returns_list_and_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/snapshot"))
        .and(query_param("ticker", "ESZ24"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/futures/v1/snapshot?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                {
                    "ticker": "ESZ24",
                    "product_code": "ES",
                    "day": { "close": 240.0 },
                    "session": { "change": 21.11, "settlement_price": 240.5, "volume": 55.0 },
                    "details": { "open_interest": 112, "settlement_date": 1753851600000000000_i64 }
                }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/snapshot"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r2",
            "results": [
                { "ticker": "ESH25", "product_code": "ES", "session": { "close": 5400.0 } }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .futures()
        .snapshots(None, Some("ESZ24"), None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].ticker.as_deref(), Some("ESZ24"));
    assert_eq!(all[0].product_code.as_deref(), Some("ES"));
    assert_eq!(
        all[0].session.as_ref().unwrap().settlement_price,
        Some(240.5)
    );
    assert_eq!(all[0].details.as_ref().unwrap().open_interest, Some(112));
    assert_eq!(all[1].ticker.as_deref(), Some("ESH25"));
}

#[tokio::test]
async fn futures_schedules_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/schedules/ES"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "r1",
            "status": "OK",
            "results": [
                { "session": "regular", "date": "2024-06-18", "open": "09:30", "close": "16:00", "settlement": "15:00" },
            ]
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let res = client.futures().schedules("ES").await.unwrap();
    let items = res.results.unwrap();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].session.as_deref(), Some("regular"));
}

#[tokio::test]
async fn futures_quotes_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/quotes/ESZ24"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/futures/v1/quotes/ESZ24?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "ask": 5300.25, "ask_size": 10.0, "bid": 5300.0, "bid_size": 10.0, "sip_timestamp": 1718606400000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/quotes/ESZ24"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "ask": 5300.5, "ask_size": 10.0, "bid": 5300.25, "bid_size": 10.0, "sip_timestamp": 1718606401000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .futures()
        .quotes("ESZ24", None, None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[1].ask, Some(5300.5));
}

#[tokio::test]
async fn futures_trades_paginates() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/trades/ESZ24"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "next_url": format!("{}/futures/v1/trades/ESZ24?cursor=p2", server.uri()),
            "request_id": "r1",
            "results": [
                { "price": 5300.0, "size": 1.0, "sip_timestamp": 1718606400000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path("/futures/v1/trades/ESZ24"))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r2",
            "results": [
                { "price": 5301.0, "size": 2.0, "sip_timestamp": 1718606401000_i64 }
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .futures()
        .trades("ESZ24", None, None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[1].price, Some(5301.0));
}

#[tokio::test]
async fn economy_inflation_expectations_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/fed/v1/inflation-expectations"))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "date": "2024-06-01", "expectation": 3.2, "survey": "Michigan", "measure": "1Y" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .economic_indicators()
        .inflation_expectations(None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].expectation, Some(3.2));
    assert_eq!(all[0].measure.as_deref(), Some("1Y"));
}

#[tokio::test]
async fn economy_labor_market_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/fed/v1/labor-market"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "date": "2024-06-01", "unemployment_rate": 4.0, "labor_force_participation_rate": 62.8, "avg_hourly_earnings": 34.5, "job_openings": 8.1 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .economic_indicators()
        .labor_market(None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].unemployment_rate, Some(4.0));
    assert_eq!(all[0].job_openings, Some(8.1));
}

#[tokio::test]
async fn economy_treasury_yields_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/fed/v1/treasury-yields"))
        .and(query_param("date", "2024-06-01"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "r1",
            "results": [
                { "date": "2024-06-01", "maturity": "10Y", "yield_percent": 4.5 },
                { "date": "2024-06-01", "maturity": "2Y", "yield_percent": 4.7 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .economic_indicators()
        .treasury_yields(Some("2024-06-01"))
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].maturity.as_deref(), Some("10Y"));
    assert_eq!(all[0].yield_percent, Some(4.5));
}

#[tokio::test]
async fn alternative_merchant_aggregates_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/consumer-spending/merchants/aggregates"))
        .and(query_param("ticker", "MC.PA"))
        .and(query_param("country", "FR"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "merchant_id": "M001", "merchant_name": "LVMH", "parent_company": "LVMH Moet Hennessy", "ticker": "MC.PA", "sector": "Consumer Discretionary", "industry": "Luxury Goods", "country": "FR", "period": "2024-Q1", "spend_amount": 1200000.0, "transaction_count": 5000, "spend_change_percent": 5.2 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .alternative()
        .merchant_aggregates(Some("MC.PA"), None, Some("FR"), None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].merchant_name.as_deref(), Some("LVMH"));
    assert_eq!(all[0].spend_change_percent, Some(5.2));
}

#[tokio::test]
async fn alternative_merchant_hierarchy_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v3/consumer-spending/merchants/hierarchy"))
        .and(query_param("sector", "Technology"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "r1",
            "results": [
                { "id": "TECH", "name": "Technology", "sector": "Technology", "level": "sector" },
                { "id": "AAPL", "name": "Apple Inc.", "ticker": "AAPL", "sector": "Technology", "industry": "Consumer Electronics", "parent_id": "TECH", "level": "merchant" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .alternative()
        .merchant_hierarchy(Some("Technology"))
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].level.as_deref(), Some("sector"));
    assert_eq!(all[1].parent_id.as_deref(), Some("TECH"));
}

#[tokio::test]
async fn partners_benzinga_analyst_ratings_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/benzinga/ratings"))
        .and(query_param("ticker", "AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "id": "ar1", "ticker": "AAPL", "firm_name": "Morgan Stanley", "rating_action": "reiterates", "new_rating": "Overweight", "price_target": 220.0, "date": "2024-06-01" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .partners()
        .benzinga()
        .analyst_ratings(Some("AAPL"))
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].firm_name.as_deref(), Some("Morgan Stanley"));
    assert_eq!(all[0].new_rating.as_deref(), Some("Overweight"));
}

#[tokio::test]
async fn partners_benzinga_earnings_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/benzinga/earnings"))
        .and(query_param("ticker", "AAPL"))
        .and(query_param("date.gte", "2024-01-01"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "id": "e1", "ticker": "AAPL", "company_name": "Apple Inc.", "date": "2024-05-02", "time": "after-market", "eps_estimate": 1.50, "eps_actual": 1.53, "revenue_estimate": 90.0, "revenue_actual": 90.8, "importance": 5 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .partners()
        .benzinga()
        .earnings(Some("AAPL"), Some("2024-01-01"), None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].eps_actual, Some(1.53));
}

#[tokio::test]
async fn partners_etf_global_analytics_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/etf-global/analytics"))
        .and(query_param("ticker", "SPY"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "ticker": "SPY", "name": "SPDR S&P 500 ETF Trust", "expense_ratio": 0.0945, "aum": 500000000000.0, "ytd_return": 15.2, "beta": 1.0, "sharpe_ratio": 1.5 },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .partners()
        .etf_global()
        .analytics(Some("SPY"))
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].ticker.as_deref(), Some("SPY"));
    assert_eq!(all[0].expense_ratio, Some(0.0945));
}

#[tokio::test]
async fn partners_etf_global_constituents_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/etf-global/SPY/constituents"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 2,
            "request_id": "r1",
            "results": [
                { "ticker": "AAPL", "name": "Apple Inc.", "weight": 7.2, "market_value": 36000000000.0, "sector": "Technology" },
                { "ticker": "MSFT", "name": "Microsoft", "weight": 6.8, "market_value": 34000000000.0, "sector": "Technology" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .partners()
        .etf_global()
        .constituents("SPY")
        .await
        .unwrap();

    assert_eq!(all.len(), 2);
    assert_eq!(all[0].ticker.as_deref(), Some("AAPL"));
    assert_eq!(all[0].weight, Some(7.2));
}

#[tokio::test]
async fn partners_tmx_corporate_events_returns_list() {
    let server = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/v1/tmx/corporate-events"))
        .and(query_param("ticker", "AAPL"))
        .and(query_param("event_type", "earnings"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 1,
            "request_id": "r1",
            "results": [
                { "id": "ce1", "ticker": "AAPL", "company_name": "Apple Inc.", "event_type": "earnings", "date": "2024-05-02", "description": "Q2 2024 earnings call" },
            ],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let all = client
        .partners()
        .tmx()
        .corporate_events(Some("AAPL"), Some("earnings"), None, None)
        .await
        .unwrap();

    assert_eq!(all.len(), 1);
    assert_eq!(all[0].event_type.as_deref(), Some("earnings"));
}

// ---------------------------------------------------------------------------
// F1 regression tests — duplicate `limit=` query param bug.
//
// When a caller supplies a custom `limit`, the SDK must emit exactly one
// `limit=<value>` query param. The bug was that endpoints appended an
// unconditional `.add("limit", "5000")` (or "1000") after the optional user
// limit, producing e.g. `limit=50&limit=5000` and silently defeating the
// caller's limit. These tests pin the fix by inspecting the raw query string
// of the received request and asserting there is exactly one `limit` pair.
// ---------------------------------------------------------------------------

/// Extract the `limit` query params (in order) from the first received request.
async fn limit_query_params(server: &MockServer) -> Vec<String> {
    let requests = server.received_requests().await.unwrap();
    assert_eq!(
        requests.len(),
        1,
        "expected exactly one request to be recorded"
    );
    requests[0]
        .url
        .query_pairs()
        .filter(|(k, _)| k == "limit")
        .map(|(_, v)| v.to_string())
        .collect()
}

#[tokio::test]
async fn f1_stocks_trades_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/trades/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .stocks()
        .trades("AAPL", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_stocks_quotes_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/quotes/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .stocks()
        .quotes("AAPL", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_options_trades_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/trades/options/O:AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .options()
        .trades("O:AAPL", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_options_quotes_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/quotes/options/O:AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .options()
        .quotes("O:AAPL", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_futures_trades_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/futures/v1/trades/ES"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .futures()
        .trades("ES", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_futures_quotes_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/futures/v1/quotes/ES"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .futures()
        .quotes("ES", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_crypto_trades_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/trades/crypto/BTC-USD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .crypto()
        .trades("BTC-USD", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_crypto_quotes_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/quotes/crypto/BTC-USD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .crypto()
        .quotes("BTC-USD", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_forex_quotes_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/quotes/forex/EUR-USD"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .forex()
        .quotes("EUR-USD", None, None, Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_economy_inflation_expectations_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/fed/v1/inflation-expectations"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .economic_indicators()
        .inflation_expectations(Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_economy_labor_market_custom_limit_single_param() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/fed/v1/labor-market"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .economic_indicators()
        .labor_market(Some(50))
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["50".to_string()]);
}

#[tokio::test]
async fn f1_default_limit_when_none_supplied() {
    // When the caller passes None, the default limit must still be emitted
    // (exactly one param). This guards against removing the default entirely.
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/trades/AAPL"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 0, "request_id": "r", "results": [], "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let _ = client
        .stocks()
        .trades("AAPL", None, None, None)
        .await
        .unwrap();

    assert_eq!(limit_query_params(&server).await, vec!["5000".to_string()]);
}

// ---------------------------------------------------------------------------
// F5 error-variant tests — HTTP 400/403/404 now map to dedicated variants
// instead of collapsing into a generic ApiError.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn f5_forbidden_maps_to_forbidden_variant() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/AAPL"))
        .respond_with(ResponseTemplate::new(403).set_body_string("Forbidden"))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let err = client.stocks().ticker("AAPL").await.unwrap_err();
    assert!(
        matches!(err, massive_sdk::error::MassiveError::Forbidden),
        "got {err:?}"
    );
}

#[tokio::test]
async fn f5_not_found_maps_to_not_found_variant() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/NOPE"))
        .respond_with(ResponseTemplate::new(404).set_body_string("Not Found"))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let err = client.stocks().ticker("NOPE").await.unwrap_err();
    assert!(
        matches!(err, massive_sdk::error::MassiveError::NotFound),
        "got {err:?}"
    );
}

#[tokio::test]
async fn f5_bad_request_maps_to_bad_request_variant() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/AAPL"))
        .respond_with(ResponseTemplate::new(400).set_body_string(r#"{"error":"bad multiplier"}"#))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let err = client.stocks().ticker("AAPL").await.unwrap_err();
    match err {
        massive_sdk::error::MassiveError::BadRequest(body) => {
            assert!(body.contains("bad multiplier"))
        }
        other => panic!("expected BadRequest, got {other:?}"),
    }
}

#[tokio::test]
async fn f5_other_4xx_maps_to_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/v3/reference/tickers/AAPL"))
        .respond_with(ResponseTemplate::new(418).set_body_string("I'm a teapot"))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", server.uri());
    let err = client.stocks().ticker("AAPL").await.unwrap_err();
    match err {
        massive_sdk::error::MassiveError::ApiError { status, .. } => assert_eq!(status, 418),
        other => panic!("expected ApiError, got {other:?}"),
    }
}

// ---------------------------------------------------------------------------
// F33/F34/F4 tests — aggregates pagination, bounded pager, retry.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn f33_aggregates_all_follows_next_url_across_pages() {
    let server = MockServer::start().await;
    let base = server.uri();
    let route = "/v2/aggs/ticker/AAPL/range/1/day/2024-01-01/2024-12-31";

    // First page: one bar + a next_url pointing at page 2.
    Mock::given(method("GET"))
        .and(path(route))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "ticker": "AAPL",
            "adjusted": true,
            "queryCount": 2,
            "resultsCount": 1,
            "results": [{ "o": 1.0, "c": 2.0, "h": 3.0, "l": 0.5, "t": 1_i64, "v": 100.0 }],
            "status": "OK",
            "request_id": "r1",
            "next_url": format!("{base}{route}?cursor=p2")
        })))
        .mount(&server)
        .await;

    // Second page: one bar, no next_url (exhausted).
    Mock::given(method("GET"))
        .and(path(route))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "ticker": "AAPL",
            "adjusted": true,
            "queryCount": 1,
            "resultsCount": 1,
            "results": [{ "o": 2.0, "c": 3.0, "h": 4.0, "l": 1.5, "t": 2_i64, "v": 200.0 }],
            "status": "OK",
            "request_id": "r2"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", base);
    let bars = client
        .stocks()
        .aggregates_all("AAPL", 1, "day", "2024-01-01", "2024-12-31")
        .await
        .unwrap();

    assert_eq!(bars.len(), 2);
    assert_eq!(bars[0].timestamp, 1);
    assert_eq!(bars[1].timestamp, 2);
}

#[tokio::test]
async fn f34_collect_max_bounds_pages() {
    let server = MockServer::start().await;
    let base = server.uri();
    let route = "/v3/reference/tickers";

    // Three pages available, but collect_max(1) should stop after the first.
    Mock::given(method("GET"))
        .and(path(route))
        .and(query_param_is_missing("cursor"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 3,
            "next_url": format!("{base}{route}?cursor=p2"),
            "request_id": "r1",
            "results": [{ "ticker": "A", "name": "A", "market": "stocks", "locale": "us", "active": true }],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(route))
        .and(query_param("cursor", "p2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "count": 3,
            "next_url": format!("{base}{route}?cursor=p3"),
            "request_id": "r2",
            "results": [{ "ticker": "B", "name": "B", "market": "stocks", "locale": "us", "active": true }],
            "status": "OK"
        })))
        .mount(&server)
        .await;

    // page 3 should never be requested when capped at 1 page.
    Mock::given(method("GET"))
        .and(path(route))
        .and(query_param("cursor", "p3"))
        .respond_with(ResponseTemplate::new(500).set_body_string("must not be reached"))
        .mount(&server)
        .await;

    let client = MassiveClient::with_base_url("test-key", base);
    let first_url = format!("{route}?limit=1000");
    let items: Vec<massive_sdk::models::stocks::TickerSummary> =
        Pager::<TickersResponse>::new(&client, first_url)
            .collect_max(1)
            .await
            .unwrap();

    assert_eq!(items.len(), 1);
    assert_eq!(items[0].ticker, "A");
}

#[cfg(feature = "retry")]
#[tokio::test]
async fn f4_retry_succeeds_after_transient_503() {
    use wiremock::matchers::header;

    let server = MockServer::start().await;
    let route = "/v3/reference/tickers/AAPL";

    // First request: 503 (retryable). Second request: 200.
    // Up to 2 sequential matches: the .up_to_n_times(1) scoping lets the 503
    // fire once, then the 200 mock takes over.
    Mock::given(method("GET"))
        .and(path(route))
        .respond_with(ResponseTemplate::new(503).set_body_string("upstream down"))
        .up_to_n_times(1)
        .mount(&server)
        .await;

    Mock::given(method("GET"))
        .and(path(route))
        .and(header("authorization", "Bearer test-key"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "request_id": "abc",
            "results": { "ticker": "AAPL", "name": "Apple Inc.", "market": "stocks", "locale": "us", "active": true },
            "status": "OK"
        })))
        .mount(&server)
        .await;

    let client = MassiveClient::builder("test-key")
        .base_url(server.uri())
        .max_retries(3)
        .build()
        .unwrap();

    // The first attempt yields 503, then the client backs off and retries.
    // Use a tiny attempt so the backoff (2s for attempt 0) keeps the test fast
    // enough — it sleeps ~2s. We accept that cost to exercise the real path.
    let ticker = client.stocks().ticker("AAPL").await.unwrap();
    assert_eq!(ticker.ticker, "AAPL");
}

// ---------------------------------------------------------------------------
// F31 deserialization edge-case tests.
// ---------------------------------------------------------------------------

#[test]
fn deserialize_empty_results_array() {
    use massive_sdk::models::stocks::TickersResponse;
    let json = r#"{"count":0,"request_id":"r","results":[],"status":"OK"}"#;
    let resp: TickersResponse = serde_json::from_str(json).unwrap();
    assert!(resp.results.as_ref().is_none_or(|v| v.is_empty()));
}

#[test]
fn deserialize_null_optional_fields() {
    use massive_sdk::models::stocks::TickerDetails;
    let json = r#"{
        "ticker": "AAPL",
        "name": null,
        "market": "stocks",
        "locale": "us",
        "active": true
    }"#;
    let details: TickerDetails = serde_json::from_str(json).unwrap();
    assert_eq!(details.ticker, "AAPL");
    assert_eq!(details.name, None);
}

#[test]
fn deserialize_unknown_fields_ignored() {
    use massive_sdk::models::stocks::TickerDetails;
    let json = r#"{
        "ticker": "AAPL",
        "name": "Apple Inc.",
        "market": "stocks",
        "locale": "us",
        "active": true,
        "future_unknown_field": "value",
        "another_new_field": 42
    }"#;
    let details: TickerDetails = serde_json::from_str(json).unwrap();
    assert_eq!(details.ticker, "AAPL");
    // Unknown fields are silently ignored — forward-compatible.
}

#[test]
fn deserialize_aggregate_response_with_null_results() {
    use massive_sdk::models::common::AggregateResponse;
    let json = r#"{
        "ticker": "AAPL",
        "adjusted": true,
        "queryCount": 0,
        "resultsCount": 0,
        "results": null,
        "status": "OK",
        "request_id": "r"
    }"#;
    let resp: AggregateResponse = serde_json::from_str(json).unwrap();
    assert!(resp.results.is_none());
}

#[test]
fn deserialize_aggregate_bar_with_optional_fields_null() {
    use massive_sdk::models::common::AggregateBar;
    let json = r#"{"o": null, "c": 100.5, "h": null, "l": null, "t": 1718606400000}"#;
    let bar: AggregateBar = serde_json::from_str(json).unwrap();
    assert_eq!(bar.open, None);
    assert_eq!(bar.close, Some(100.5));
    assert_eq!(bar.timestamp, 1718606400000);
}

#[test]
fn deserialize_ticker_with_extra_nested_object() {
    use massive_sdk::models::stocks::TickerDetails;
    let json = r#"{
        "ticker": "AAPL",
        "name": "Apple Inc.",
        "market": "stocks",
        "locale": "us",
        "active": true,
        "branding": { "logo_url": "https://example.com/logo.png", "icon_url": "https://example.com/icon.png" }
    }"#;
    let details: TickerDetails = serde_json::from_str(json).unwrap();
    assert_eq!(details.ticker, "AAPL");
}
