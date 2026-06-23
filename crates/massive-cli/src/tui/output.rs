//! Format a value returned by a TUI spec into human-readable text.
//!
//! We downcast the type-erased `Box<dyn Any>` to one of the known response
//! shapes and render accordingly:
//!   - List of items → an `comfy-table` with one column per field
//!   - Single structs → key/value pairs
//!   - Anything else → Rust `Debug` (fallback)
//!
//! New downcast arms are added as new spec return types are introduced.

// The imports below cover every response type that `format_value` downcasts
// to. Some may appear unused depending on feature flags — scope the allow to
// this import block only (F28: was previously a module-wide suppression that
// hid genuine lints).
use comfy_table::{Cell, ContentArrangement, Row, Table};
use massive_sdk::error::MassiveError;
#[allow(unused_imports)]
use massive_sdk::models::alternative::{MerchantAggregate, MerchantNode};
use massive_sdk::models::common::AggregateResponse;
#[allow(unused_imports)]
use massive_sdk::models::economy::{
    Inflation, InflationExpectation, LaborMarketEntry, TreasuryYield,
};
use massive_sdk::models::forex::CurrencyConversion;
#[allow(unused_imports)]
use massive_sdk::models::futures::{
    FuturesContract, FuturesContractSnapshot, FuturesContractSnapshotResponse,
    FuturesExchangesResponse, FuturesMarketStatusResponse, FuturesProduct, FuturesQuote,
    FuturesSchedulesResponse, FuturesTrade,
};
use massive_sdk::models::indices::IndicesAggregateResponse;
#[allow(unused_imports)]
use massive_sdk::models::options::{OptionChainResponse, OptionsContract, OptionsContractResponse};
#[allow(unused_imports)]
use massive_sdk::models::stocks::{
    BalanceSheet, BalanceSheetsResponse, CashFlowStatement, CashFlowStatementsResponse,
    ConditionCodesResponse, DailyMarketSummaryResponse, DailyTickerSummaryResponse, Dividend,
    DividendsResponse, EightKTextResponse, EmaResponse, ExchangesResponse, FinancialRatio,
    FloatResponse, Form3Response, Form4Response, FullMarketSnapshotResponse, IncomeStatement,
    IncomeStatementsResponse, InsiderFiling, Ipo, IposResponse, LastQuoteResponse,
    LastTradeResponse, MacdResponse, MarketHolidaysResponse, MarketStatusResponse, NewsArticle,
    NewsResponse, Quote, QuotesResponse, RatiosResponse, RelatedTickersResponse, RiskFactor,
    RiskFactorsResponse, RsiResponse, SecEdgarIndexEntry, SecEdgarIndexResponse, ShortInterest,
    ShortInterestResponse, ShortVolume, ShortVolumeResponse, SmaResponse, TenKSection,
    TenKSectionsResponse, ThirteenFFiling, TickerChange, TickerDetails, TickerEventsResponse,
    TickerMover, TickerResponse, TickerSnapshotResponse, TickerTypesResponse, TickersResponse,
    TopMarketMoversResponse, Trade, TradesResponse,
};
use std::any::Any;

/// Render a type-erased SDK value as nicely-formatted text.
pub fn format_value(value: &(dyn Any + Send)) -> String {
    if let Some(r) = downcast_ref::<TickerDetails>(value) {
        return render_kv(&[
            ("ticker", r.ticker.clone()),
            ("name", r.name.clone().unwrap_or_default()),
            ("market", r.market.clone().unwrap_or_default()),
            ("locale", r.locale.clone().unwrap_or_default()),
            (
                "active",
                r.active.map(|b| b.to_string()).unwrap_or_default(),
            ),
            ("cik", r.cik.clone().unwrap_or_default()),
            ("currency", r.currency_name.clone().unwrap_or_default()),
            (
                "primary_exchange",
                r.primary_exchange.clone().unwrap_or_default(),
            ),
            (
                "market_cap",
                r.market_cap.map(format_f64).unwrap_or_default(),
            ),
            ("homepage", r.homepage_url.clone().unwrap_or_default()),
        ]);
    }
    if let Some(r) = downcast_ref::<TickerResponse>(value) {
        return format_value(&r.results);
    }
    if let Some(r) = downcast_ref::<TickersResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |t| {
                vec![
                    Cell::new(&t.ticker),
                    Cell::new(t.name.clone().unwrap_or_default()),
                    Cell::new(t.market.clone().unwrap_or_default()),
                    Cell::new(t.locale.clone().unwrap_or_default()),
                ]
            },
            &["ticker", "name", "market", "locale"],
        );
    }
    if let Some(r) = downcast_ref::<AggregateResponse>(value) {
        let bars = r.results.clone().unwrap_or_default();
        return render_list(
            &bars,
            |b| {
                vec![
                    Cell::new(b.timestamp.to_string()),
                    Cell::new(b.open.map(format_f64).unwrap_or_default()),
                    Cell::new(b.high.map(format_f64).unwrap_or_default()),
                    Cell::new(b.low.map(format_f64).unwrap_or_default()),
                    Cell::new(b.close.map(format_f64).unwrap_or_default()),
                    Cell::new(b.volume.map(format_f64).unwrap_or_default()),
                ]
            },
            &["timestamp_ms", "open", "high", "low", "close", "volume"],
        );
    }
    if let Some(r) = downcast_ref::<IndicesAggregateResponse>(value) {
        let bars = r.results.clone().unwrap_or_default();
        return render_list(
            &bars,
            |b| {
                vec![
                    Cell::new(b.timestamp.to_string()),
                    Cell::new(b.open.map(format_f64).unwrap_or_default()),
                    Cell::new(b.high.map(format_f64).unwrap_or_default()),
                    Cell::new(b.low.map(format_f64).unwrap_or_default()),
                    Cell::new(b.close.map(format_f64).unwrap_or_default()),
                ]
            },
            &["timestamp_ms", "open", "high", "low", "close"],
        );
    }
    if let Some(r) = downcast_ref::<DailyMarketSummaryResponse>(value) {
        let bars = r.results.clone().unwrap_or_default();
        return render_list(
            &bars,
            |b| {
                vec![
                    Cell::new(&b.ticker),
                    Cell::new(b.open.map(format_f64).unwrap_or_default()),
                    Cell::new(b.close.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "open", "close"],
        );
    }
    if let Some(r) = downcast_ref::<DailyTickerSummaryResponse>(value) {
        return format_value(&r.results);
    }
    if let Some(r) = downcast_ref::<ExchangesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |e| {
                vec![
                    Cell::new(e.id.to_string()),
                    Cell::new(e.r#type.clone()),
                    Cell::new(e.market.clone()),
                    Cell::new(e.name.clone()),
                ]
            },
            &["id", "type", "market", "name"],
        );
    }
    if let Some(r) = downcast_ref::<MarketHolidaysResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |h| vec![Cell::new(&h.date), Cell::new(&h.name), Cell::new(&h.status)],
            &["date", "name", "status"],
        );
    }
    if let Some(r) = downcast_ref::<MarketStatusResponse>(value) {
        let s = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("market", s.market),
            ("server_time", s.server_time.unwrap_or_default()),
        ]);
    }
    if let Some(r) = downcast_ref::<ConditionCodesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |c| {
                vec![
                    Cell::new(c.id.to_string()),
                    Cell::new(c.asset_class.clone().unwrap_or_default()),
                    Cell::new(c.r#type.clone().unwrap_or_default()),
                    Cell::new(c.name.clone()),
                ]
            },
            &["id", "asset_class", "type", "name"],
        );
    }
    if let Some(r) = downcast_ref::<FullMarketSnapshotResponse>(value) {
        let snaps = r.results.clone().unwrap_or_default();
        return render_list(
            &snaps,
            |s| {
                vec![
                    Cell::new(s.ticker.clone().unwrap_or_default()),
                    Cell::new(
                        s.day
                            .as_ref()
                            .and_then(|d| d.close)
                            .map(format_f64)
                            .unwrap_or_default(),
                    ),
                ]
            },
            &["ticker", "close"],
        );
    }
    if let Some(r) = downcast_ref::<TickerSnapshotResponse>(value) {
        let s = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("ticker", s.ticker.clone().unwrap_or_default()),
            (
                "day_close",
                s.day
                    .as_ref()
                    .and_then(|d| d.close)
                    .map(format_f64)
                    .unwrap_or_default(),
            ),
            (
                "last_ask",
                s.last_quote
                    .as_ref()
                    .and_then(|q| q.ask)
                    .map(format_f64)
                    .unwrap_or_default(),
            ),
            (
                "last_bid",
                s.last_quote
                    .as_ref()
                    .and_then(|q| q.bid)
                    .map(format_f64)
                    .unwrap_or_default(),
            ),
        ]);
    }
    if let Some(r) = downcast_ref::<TopMarketMoversResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |m| {
                vec![
                    Cell::new(m.ticker.clone().unwrap_or_default()),
                    Cell::new(m.price.map(format_f64).unwrap_or_default()),
                    Cell::new(m.todays_change_percent.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "price", "change_pct"],
        );
    }
    if let Some(r) = downcast_ref::<CurrencyConversion>(value) {
        return render_kv(&[
            ("from", r.from.clone()),
            ("to", r.to.clone()),
            ("initial_amount", r.initial_amount.to_string()),
            ("converted", r.converted.to_string()),
        ]);
    }
    if let Some(r) = downcast_ref::<LastTradeResponse>(value) {
        let t = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("ticker", t.ticker.clone().unwrap_or_default()),
            ("price", t.p.map(format_f64).unwrap_or_default()),
            ("size", t.s.map(format_f64).unwrap_or_default()),
        ]);
    }
    if let Some(r) = downcast_ref::<LastQuoteResponse>(value) {
        let q = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("ticker", q.ticker.clone().unwrap_or_default()),
            ("ask", q.ask_price.map(format_f64).unwrap_or_default()),
            ("bid", q.bid_price.map(format_f64).unwrap_or_default()),
        ]);
    }
    if let Some(r) = downcast_ref::<TradesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |t| {
                vec![
                    Cell::new(
                        t.sip_timestamp
                            .map(|n: i64| n.to_string())
                            .unwrap_or_default(),
                    ),
                    Cell::new(t.p.map(format_f64).unwrap_or_default()),
                    Cell::new(t.s.map(format_f64).unwrap_or_default()),
                ]
            },
            &["sip_timestamp", "price", "size"],
        );
    }
    if let Some(r) = downcast_ref::<QuotesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |q| {
                vec![
                    Cell::new(q.sip_timestamp.map(|n| n.to_string()).unwrap_or_default()),
                    Cell::new(q.ask_price.map(format_f64).unwrap_or_default()),
                    Cell::new(q.bid_price.map(format_f64).unwrap_or_default()),
                ]
            },
            &["sip_timestamp", "ask", "bid"],
        );
    }
    if let Some(r) = downcast_ref::<SmaResponse>(value) {
        let x = r.results.clone().unwrap_or_default();
        let v = x.values.clone();
        return render_list(
            &v,
            |v| {
                vec![
                    Cell::new(v.timestamp.map(|n: i64| n.to_string()).unwrap_or_default()),
                    Cell::new(v.value.map(format_f64).unwrap_or_default()),
                ]
            },
            &["timestamp", "value"],
        );
    }
    if let Some(r) = downcast_ref::<EmaResponse>(value) {
        let v = r.results.clone().unwrap_or_default().values.clone();
        return render_list(
            &v,
            |v| {
                vec![
                    Cell::new(v.timestamp.map(|n: i64| n.to_string()).unwrap_or_default()),
                    Cell::new(v.value.map(format_f64).unwrap_or_default()),
                ]
            },
            &["timestamp", "value"],
        );
    }
    if let Some(r) = downcast_ref::<RsiResponse>(value) {
        let v = r.results.clone().unwrap_or_default().values.clone();
        return render_list(
            &v,
            |v| {
                vec![
                    Cell::new(v.timestamp.map(|n: i64| n.to_string()).unwrap_or_default()),
                    Cell::new(v.value.map(format_f64).unwrap_or_default()),
                ]
            },
            &["timestamp", "rsi"],
        );
    }
    if let Some(r) = downcast_ref::<MacdResponse>(value) {
        let v = r.results.clone().unwrap_or_default().values.clone();
        return render_list(
            &v,
            |v| {
                vec![
                    Cell::new(v.timestamp.map(|n: i64| n.to_string()).unwrap_or_default()),
                    Cell::new(v.value.map(format_f64).unwrap_or_default()),
                    Cell::new(v.signal.map(format_f64).unwrap_or_default()),
                    Cell::new(v.histogram.map(format_f64).unwrap_or_default()),
                ]
            },
            &["timestamp", "macd", "signal", "histogram"],
        );
    }
    if let Some(r) = downcast_ref::<NewsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |n| {
                vec![
                    Cell::new(n.published_utc.clone().unwrap_or_default()),
                    Cell::new(n.title.clone().unwrap_or_default()),
                    Cell::new(
                        n.publisher
                            .as_ref()
                            .and_then(|p| p.name.clone())
                            .unwrap_or_default(),
                    ),
                ]
            },
            &["published_utc", "title", "publisher"],
        );
    }
    if let Some(r) = downcast_ref::<DividendsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |d| {
                vec![
                    Cell::new(d.ticker.clone().unwrap_or_default()),
                    Cell::new(d.ex_dividend_date.clone().unwrap_or_default()),
                    Cell::new(d.amount.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "ex_date", "amount"],
        );
    }
    if let Some(r) = downcast_ref::<FloatResponse>(value) {
        let f = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("ticker", f.ticker.clone().unwrap_or_default()),
            (
                "free_float",
                f.free_float.map(format_f64).unwrap_or_default(),
            ),
            (
                "free_float_pct",
                f.free_float_percent.map(format_f64).unwrap_or_default(),
            ),
        ]);
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::BalanceSheetsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |b| {
                vec![
                    Cell::new(b.ticker.clone().unwrap_or_default()),
                    Cell::new(b.fiscal_year.clone().unwrap_or_default()),
                    Cell::new(b.fiscal_period.clone().unwrap_or_default()),
                    Cell::new(b.total_assets.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "fiscal_year", "period", "total_assets"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::CashFlowStatementsResponse>(value)
    {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |c| {
                vec![
                    Cell::new(c.ticker.clone().unwrap_or_default()),
                    Cell::new(c.fiscal_year.clone().unwrap_or_default()),
                    Cell::new(c.net_cash_flow.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "fiscal_year", "net_cash_flow"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::IncomeStatementsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |i| {
                vec![
                    Cell::new(i.ticker.clone().unwrap_or_default()),
                    Cell::new(i.fiscal_year.clone().unwrap_or_default()),
                    Cell::new(i.revenues.map(format_f64).unwrap_or_default()),
                    Cell::new(i.net_income_loss.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "fiscal_year", "revenues", "net_income"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::RatiosResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |x| {
                vec![
                    Cell::new(x.ticker.clone().unwrap_or_default()),
                    Cell::new(x.fiscal_year.clone().unwrap_or_default()),
                    Cell::new(x.price_to_earnings.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "fiscal_year", "p_e"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::ShortInterestResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |s| {
                vec![
                    Cell::new(s.ticker.clone().unwrap_or_default()),
                    Cell::new(s.settlement_date.clone().unwrap_or_default()),
                    Cell::new(s.short_interest.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "settlement_date", "short_interest"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::ShortVolumeResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |s| {
                vec![
                    Cell::new(s.ticker.clone().unwrap_or_default()),
                    Cell::new(s.date.clone().unwrap_or_default()),
                    Cell::new(s.short_volume_percent.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "date", "short_pct"],
        );
    }
    if let Some(r) = downcast_ref::<SecEdgarIndexResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |e| {
                vec![
                    Cell::new(e.accession_number.clone().unwrap_or_default()),
                    Cell::new(e.form_type.clone().unwrap_or_default()),
                    Cell::new(e.ticker.clone().unwrap_or_default()),
                    Cell::new(e.filing_date.clone().unwrap_or_default()),
                ]
            },
            &["accession", "form", "ticker", "filing_date"],
        );
    }
    if let Some(r) = downcast_ref::<TenKSectionsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        let mut out = String::new();
        out.push_str(&format!("10-K sections ({} results):\n\n", items.len()));
        for (i, s) in items.iter().enumerate() {
            out.push_str(&format!(
                "[{}] ticker={}  filing_date={}  section={}\n",
                i + 1,
                s.ticker.clone().unwrap_or_default(),
                s.filing_date.clone().unwrap_or_default(),
                s.section_type.clone().unwrap_or_default(),
            ));
            if let Some(content) = s.content.as_deref().filter(|c| !c.is_empty()) {
                out.push('\n');
                out.push_str(&render_long_text("content", content));
            }
            out.push_str("\n\n");
        }
        return out;
    }
    if let Some(r) = downcast_ref::<EightKTextResponse>(value) {
        let t = r.results.clone().unwrap_or_default();
        let mut out = render_kv(&[
            ("ticker", t.ticker.clone().unwrap_or_default()),
            ("filing_date", t.filing_date.clone().unwrap_or_default()),
            ("item", t.item_number.clone().unwrap_or_default()),
        ]);
        if let Some(content) = t.content.as_deref().filter(|c| !c.is_empty()) {
            out.push('\n');
            out.push_str(&render_long_text("content", content));
        }
        return out;
    }
    if let Some(r) = downcast_ref::<Form3Response>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |f| {
                vec![
                    Cell::new(f.ticker.clone().unwrap_or_default()),
                    Cell::new(f.insider_name.clone().unwrap_or_default()),
                    Cell::new(f.filing_date.clone().unwrap_or_default()),
                ]
            },
            &["ticker", "insider", "filing_date"],
        );
    }
    if let Some(r) = downcast_ref::<Form4Response>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |f| {
                vec![
                    Cell::new(f.ticker.clone().unwrap_or_default()),
                    Cell::new(f.insider_name.clone().unwrap_or_default()),
                    Cell::new(f.shares.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "insider", "shares"],
        );
    }
    if let Some(r) = downcast_ref::<RiskFactorsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |r| {
                vec![
                    Cell::new(r.ticker.clone().unwrap_or_default()),
                    Cell::new(r.category.clone().unwrap_or_default()),
                    Cell::new(r.severity.clone().unwrap_or_default()),
                ]
            },
            &["ticker", "category", "severity"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::TickerEventsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |e| {
                vec![
                    Cell::new(e.ticker.clone().unwrap_or_default()),
                    Cell::new(e.r#type.clone().unwrap_or_default()),
                    Cell::new(e.date.clone().unwrap_or_default()),
                ]
            },
            &["ticker", "type", "date"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::stocks::IposResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |i| {
                vec![
                    Cell::new(i.ticker.clone().unwrap_or_default()),
                    Cell::new(i.issuer_name.clone().unwrap_or_default()),
                    Cell::new(i.listing_date.clone().unwrap_or_default()),
                    Cell::new(i.offer_price.map(format_f64).unwrap_or_default()),
                ]
            },
            &["ticker", "issuer", "listing_date", "offer_price"],
        );
    }
    if let Some(r) = downcast_ref::<TickerTypesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |t| {
                vec![
                    Cell::new(t.code.clone().unwrap_or_default()),
                    Cell::new(t.description.clone().unwrap_or_default()),
                ]
            },
            &["code", "description"],
        );
    }
    if let Some(r) = downcast_ref::<RelatedTickersResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |t| vec![Cell::new(t.ticker.clone().unwrap_or_default())],
            &["ticker"],
        );
    }
    if let Some(r) = downcast_ref::<OptionsContractResponse>(value) {
        return format_value(&r.results);
    }
    if let Some(r) = downcast_ref::<OptionsContract>(value) {
        return render_kv(&[
            ("ticker", r.ticker.clone()),
            (
                "underlying",
                r.underlying_ticker.clone().unwrap_or_default(),
            ),
            ("type", r.contract_type.clone().unwrap_or_default()),
            ("strike", r.strike_price.map(format_f64).unwrap_or_default()),
            ("expiration", r.expiration_date.clone().unwrap_or_default()),
        ]);
    }
    if let Some(r) = downcast_ref::<OptionChainResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |c| {
                vec![
                    Cell::new(
                        c.details
                            .as_ref()
                            .map(|d| d.ticker.clone())
                            .unwrap_or_default(),
                    ),
                    Cell::new(
                        c.details
                            .as_ref()
                            .and_then(|d| d.contract_type.clone())
                            .unwrap_or_default(),
                    ),
                    Cell::new(
                        c.details
                            .as_ref()
                            .and_then(|d| d.strike_price)
                            .map(format_f64)
                            .unwrap_or_default(),
                    ),
                    Cell::new(
                        c.last_quote
                            .as_ref()
                            .and_then(|q| q.midpoint)
                            .map(format_f64)
                            .unwrap_or_default(),
                    ),
                ]
            },
            &["ticker", "type", "strike", "midpoint"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::economy::InflationResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |i| {
                vec![
                    Cell::new(i.date.clone()),
                    Cell::new(i.cpi.map(format_f64).unwrap_or_default()),
                    Cell::new(i.pce.map(format_f64).unwrap_or_default()),
                ]
            },
            &["date", "cpi", "pce"],
        );
    }
    if let Some(r) =
        downcast_ref::<massive_sdk::models::economy::InflationExpectationsResponse>(value)
    {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |i| {
                vec![
                    Cell::new(i.date.clone().unwrap_or_default()),
                    Cell::new(i.expectation.map(format_f64).unwrap_or_default()),
                    Cell::new(i.measure.clone().unwrap_or_default()),
                ]
            },
            &["date", "expectation", "measure"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::economy::LaborMarketResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |l| {
                vec![
                    Cell::new(l.date.clone().unwrap_or_default()),
                    Cell::new(l.unemployment_rate.map(format_f64).unwrap_or_default()),
                    Cell::new(l.job_openings.map(format_f64).unwrap_or_default()),
                ]
            },
            &["date", "unemployment", "job_openings"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::economy::TreasuryYieldsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |y| {
                vec![
                    Cell::new(y.maturity.clone().unwrap_or_default()),
                    Cell::new(y.yield_percent.map(format_f64).unwrap_or_default()),
                ]
            },
            &["maturity", "yield_pct"],
        );
    }
    if let Some(r) =
        downcast_ref::<massive_sdk::models::alternative::MerchantAggregatesResponse>(value)
    {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |m| {
                vec![
                    Cell::new(m.merchant_name.clone().unwrap_or_default()),
                    Cell::new(m.country.clone().unwrap_or_default()),
                    Cell::new(m.spend_amount.map(format_f64).unwrap_or_default()),
                ]
            },
            &["merchant", "country", "spend"],
        );
    }
    if let Some(r) =
        downcast_ref::<massive_sdk::models::alternative::MerchantHierarchyResponse>(value)
    {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |m| {
                vec![
                    Cell::new(m.name.clone().unwrap_or_default()),
                    Cell::new(m.level.clone().unwrap_or_default()),
                    Cell::new(m.parent_id.clone().unwrap_or_default()),
                ]
            },
            &["name", "level", "parent"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::futures::FuturesAggregateResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |b| {
                vec![
                    Cell::new(b.ticker.clone()),
                    Cell::new(b.close.map(format_f64).unwrap_or_default()),
                    Cell::new(b.volume.map(|n| n.to_string()).unwrap_or_default()),
                ]
            },
            &["ticker", "close", "volume"],
        );
    }
    if let Some(r) = downcast_ref::<massive_sdk::models::futures::FuturesProductsResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |p| {
                vec![
                    Cell::new(p.code.clone().unwrap_or_default()),
                    Cell::new(p.name.clone().unwrap_or_default()),
                    Cell::new(p.exchange.clone().unwrap_or_default()),
                ]
            },
            &["code", "name", "exchange"],
        );
    }
    if let Some(r) = downcast_ref::<FuturesContractSnapshotResponse>(value) {
        let s = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("ticker", s.ticker.clone().unwrap_or_default()),
            (
                "close",
                s.day
                    .as_ref()
                    .and_then(|d| d.close)
                    .map(format_f64)
                    .unwrap_or_default(),
            ),
            (
                "settlement",
                s.settlement_price.map(format_f64).unwrap_or_default(),
            ),
        ]);
    }
    if let Some(r) = downcast_ref::<FuturesMarketStatusResponse>(value) {
        let s = r.results.clone().unwrap_or_default();
        return render_kv(&[
            ("market", s.market.unwrap_or_default()),
            ("server_time", s.server_time.unwrap_or_default()),
        ]);
    }
    if let Some(r) = downcast_ref::<FuturesExchangesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |e| {
                vec![
                    Cell::new(e.id.map(|n| n.to_string()).unwrap_or_default()),
                    Cell::new(e.exchange_type.clone().unwrap_or_default()),
                    Cell::new(e.name.clone().unwrap_or_default()),
                ]
            },
            &["id", "type", "name"],
        );
    }
    if let Some(r) = downcast_ref::<FuturesSchedulesResponse>(value) {
        let items = r.results.clone().unwrap_or_default();
        return render_list(
            &items,
            |s| {
                vec![
                    Cell::new(s.date.clone().unwrap_or_default()),
                    Cell::new(s.session.clone().unwrap_or_default()),
                ]
            },
            &["date", "session"],
        );
    }

    // Final fallback: Debug.
    format!("{value:#?}")
}

fn downcast_ref<T: 'static>(value: &(dyn Any + Send)) -> Option<&T> {
    value.downcast_ref::<T>()
}

/// Threshold above which a text field is rendered as a multi-line block
/// so the result Paragraph can scroll it. Below the threshold, the field
/// is rendered inline on one line.
const LONG_TEXT_THRESHOLD: usize = 500;

/// Render `content` with a label. Short content is rendered inline on
/// one line; long content is rendered as a multi-line block with a
/// divider above and below, so the result view's `Paragraph` can
/// preserve the newlines and let the user scroll through.
fn render_long_text(label: &str, content: &str) -> String {
    if content.len() <= LONG_TEXT_THRESHOLD {
        return format!("{label}: {content}");
    }
    let divider = "─".repeat(60);
    format!(
        "{label} ({} chars):\n{divider}\n{content}\n{divider}",
        content.len()
    )
}

fn render_kv(pairs: &[(&str, String)]) -> String {
    let mut table = Table::new();
    table
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(vec!["field", "value"]);
    for (k, v) in pairs {
        table.add_row(Row::from(vec![Cell::new(*k), Cell::new(v)]));
    }
    table.to_string()
}

fn render_list<T, F>(items: &[T], row: F, headers: &[&str]) -> String
where
    F: Fn(&T) -> Vec<Cell>,
{
    let mut table = Table::new();
    table
        .set_content_arrangement(ContentArrangement::Dynamic)
        .set_header(headers);
    for item in items {
        table.add_row(Row::from(row(item)));
    }
    table.to_string()
}

fn format_f64(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        format!("{:.4}", v)
    }
}

/// Format a `MassiveError` for display in the TUI result view.
/// Multi-line block with status, truncated body, request_id, and a
/// per-variant suggestion. The result view's `Paragraph` widget
/// preserves newlines, so the user can scroll through the details.
pub fn format_error(e: &MassiveError) -> String {
    let mut out = String::new();
    match e {
        MassiveError::Http(err) => {
            out.push_str("HTTP transport error\n");
            out.push_str(&format!("  {err}\n"));
            out.push_str("\nSuggestion: check your network connection\n");
        }
        MassiveError::Json(err) => {
            out.push_str("JSON deserialization error\n");
            out.push_str(&format!("  {err}\n"));
            out.push_str("\nSuggestion: the API may have changed; check for SDK updates\n");
        }
        MassiveError::MissingApiKey => {
            out.push_str("Missing API key\n");
            out.push_str("\nSuggestion: set the MASSIVE_API_KEY environment variable\n");
        }
        MassiveError::Unauthorized => {
            out.push_str("Unauthorized (HTTP 401)\n");
            out.push_str("\nSuggestion: check that MASSIVE_API_KEY is valid\n");
        }
        MassiveError::Forbidden => {
            out.push_str("Forbidden (HTTP 403)\n");
            out.push_str("\nSuggestion: your API key lacks permission for this resource\n");
        }
        MassiveError::NotFound => {
            out.push_str("Not found (HTTP 404)\n");
            out.push_str("\nSuggestion: check the ticker/symbol and endpoint path\n");
        }
        MassiveError::BadRequest(body) => {
            out.push_str("Bad request (HTTP 400)\n");
            if !body.is_empty() {
                let (truncated, was_truncated) = truncate_chars(body, 500);
                out.push_str(&format!("\nResponse body:\n{truncated}"));
                if was_truncated {
                    let remaining = body.chars().count().saturating_sub(500);
                    out.push_str(&format!("\n  ... ({remaining} more chars truncated)\n"));
                } else {
                    out.push('\n');
                }
            }
            out.push_str("\nSuggestion: check the request parameters\n");
        }
        MassiveError::RateLimited => {
            out.push_str("Rate limited (HTTP 429)\n");
            out.push_str("\nSuggestion: wait before retrying; check your plan's rate limits\n");
        }
        MassiveError::ApiError {
            status,
            body,
            request_id,
        } => {
            out.push_str(&format!("API error (HTTP {status})\n"));
            if !body.is_empty() {
                let (truncated, was_truncated) = truncate_chars(body, 500);
                out.push_str(&format!("\nResponse body:\n{truncated}"));
                if was_truncated {
                    let remaining = body.chars().count().saturating_sub(500);
                    out.push_str(&format!("\n  ... ({remaining} more chars truncated)\n"));
                } else {
                    out.push('\n');
                }
            }
            if let Some(req_id) = request_id {
                out.push_str(&format!("\nRequest ID: {req_id}\n"));
                out.push_str("  (include this in support tickets)\n");
            }
        }
        MassiveError::Other(msg) => {
            out.push_str(&format!("Error: {msg}\n"));
        }
        // `MassiveError` is `#[non_exhaustive]` in the SDK crate, so a wildcard
        // arm is required here to stay forward-compatible with new variants.
        _ => {
            out.push_str(&format!("Error: {e}\n"));
        }
    }
    out
}

/// Truncate `s` to at most `max_chars` characters (UTF-8 safe).
/// Returns the truncated string and whether truncation occurred.
fn truncate_chars(s: &str, max_chars: usize) -> (String, bool) {
    let total = s.chars().count();
    if total <= max_chars {
        return (s.to_string(), false);
    }
    let truncated: String = s.chars().take(max_chars).collect();
    (truncated, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn format_error_unauthorized_mentions_401_and_key() {
        let s = format_error(&MassiveError::Unauthorized);
        assert!(s.contains("401"));
        assert!(s.contains("MASSIVE_API_KEY"));
    }

    #[test]
    fn format_error_missing_api_key_suggests_env_var() {
        let s = format_error(&MassiveError::MissingApiKey);
        assert!(s.contains("Missing API key"));
        assert!(s.contains("MASSIVE_API_KEY"));
    }

    #[test]
    fn format_error_rate_limited_mentions_retry() {
        let s = format_error(&MassiveError::RateLimited);
        assert!(s.contains("429"));
        assert!(s.contains("wait"));
    }

    #[test]
    fn format_error_api_error_includes_status_body_and_request_id() {
        let e = MassiveError::ApiError {
            status: 500,
            body: r#"{"request_id":"req-abc","error":"oops"}"#.into(),
            request_id: Some("req-abc".into()),
        };
        let s = format_error(&e);
        assert!(s.contains("500"));
        assert!(s.contains("req-abc"));
        assert!(s.contains("support tickets"));
        assert!(s.contains("oops"));
    }

    #[test]
    fn format_error_truncates_long_body() {
        let long = "x".repeat(2000);
        let e = MassiveError::ApiError {
            status: 500,
            body: long,
            request_id: None,
        };
        let s = format_error(&e);
        assert!(s.contains("truncated"));
        // The formatted output is much shorter than the original body.
        assert!(s.len() < 1000);
    }

    #[test]
    fn truncate_chars_handles_short_strings() {
        let (s, was_truncated) = truncate_chars("hello", 10);
        assert_eq!(s, "hello");
        assert!(!was_truncated);
    }

    #[test]
    fn truncate_chars_handles_exact_boundary() {
        let (s, was_truncated) = truncate_chars("hello", 5);
        assert_eq!(s, "hello");
        assert!(!was_truncated);
    }

    #[test]
    fn truncate_chars_truncates_long_strings() {
        let (s, was_truncated) = truncate_chars("hello world", 5);
        assert_eq!(s, "hello");
        assert!(was_truncated);
    }

    #[test]
    fn truncate_chars_is_utf8_safe() {
        // 4-byte chars: each emoji is 1 char but 4 bytes.
        let s = "🎉🎉🎉🎉🎉";
        let (truncated, was_truncated) = truncate_chars(s, 3);
        assert_eq!(truncated.chars().count(), 3);
        assert!(was_truncated);
    }
}
