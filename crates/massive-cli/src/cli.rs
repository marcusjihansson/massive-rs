//! This is a giant CLI file which is a single file for use with the CLI
//! Refer to the dispatch/ dir for the CLI implementation on an per asset basis

use crate::output::OutputFormat;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "massive")]
#[command(about = "CLI for the Massive financial data API")]
pub struct Cli {
    /// API key. Overrides MASSIVE_API_KEY env var and the config file.
    /// Get your key at <https://massive.com>
    #[arg(long)]
    pub api_key: Option<String>,

    /// Base URL for the Massive API. Overrides the `MASSIVE_BASE_URL`
    /// environment variable and the production default
    /// (`https://api.massive.com`). Useful for staging/test endpoints.
    #[arg(long)]
    pub base_url: Option<String>,

    /// Output format for successful results. `debug` (default) prints the
    /// pretty Rust value; `json` / `raw-json` serialize for pipelines;
    /// `csv` and `table` suit list responses.
    #[arg(long, value_enum, global = true, default_value_t = OutputFormat::Debug)]
    pub output: OutputFormat,

    /// Increase logging verbosity. Repeats increase the level
    /// (`-v` = info, `-vv` = debug, `-vvv` = trace). Logging is off by default
    /// and is also controlled by the `RUST_LOG` environment variable.
    #[arg(short = 'v', long = "verbose", action = clap::ArgAction::Count, global = true)]
    pub verbose: u8,

    #[command(subcommand)]
    pub command: AssetCommands,
}

#[derive(Subcommand)]
pub enum AssetCommands {
    #[command(subcommand)]
    Stocks(StocksCommands),
    #[command(subcommand)]
    Options(OptionsCommands),
    #[command(subcommand)]
    Futures(FuturesCommands),
    #[command(subcommand)]
    Crypto(CryptoCommands),
    #[command(subcommand)]
    Forex(ForexCommands),
    #[command(subcommand)]
    Indices(IndicesCommands),
    #[command(subcommand)]
    Econ(EconCommands),

    /// Alternative data (Fable European consumer spending)
    #[command(subcommand)]
    Alt(AltCommands),

    /// Third-party partner data (Benzinga, ETF Global, TMX)
    #[command(subcommand)]
    Partners(PartnersCliCommands),

    /// Launch the interactive TUI (default when no subcommand is given).
    Tui,

    /// Generate shell completions for the `massive` CLI.
    ///
    /// Print to stdout; redirect to your shell's completion directory, e.g.
    /// `massive completions zsh > ~/.zsh/completions/_massive`.
    Completions {
        /// The target shell (bash, zsh, fish, powershell, elvish).
        shell: clap_complete::Shell,
    },
}

#[derive(Subcommand)]
pub enum StocksCommands {
    Ticker {
        symbol: String,
    },
    Aggregates {
        symbol: String,
        multiplier: u32,
        timespan: String,
        from: String,
        to: String,
    },
    Prev {
        symbol: String,
    },
    AllTickers,
    Exchanges,
    MarketHolidays,
    MarketStatus,
    ConditionCodes {
        asset_class: String,
    },
    DailyMarketSummary {
        date: String,
    },
    DailyTickerSummary {
        symbol: String,
        date: String,
    },
    Dividends {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long, name = "ex-dividend-date-gte")]
        ex_dividend_date_gte: Option<String>,
        #[arg(long, name = "ex-dividend-date-lte")]
        ex_dividend_date_lte: Option<String>,
        #[arg(long)]
        frequency: Option<i64>,
        #[arg(long, name = "distribution-type")]
        distribution_type: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        sort: Option<String>,
    },
    ReferenceDividends {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Splits {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long, name = "execution-date-gte")]
        execution_date_gte: Option<String>,
        #[arg(long, name = "execution-date-lte")]
        execution_date_lte: Option<String>,
        #[arg(long, name = "adjustment-type")]
        adjustment_type: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        sort: Option<String>,
    },
    ReferenceSplits {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Ipos {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long = "listing-date-gte")]
        listing_date_gte: Option<String>,
        #[arg(long = "listing-date-lte")]
        listing_date_lte: Option<String>,
    },
    TickerEvents {
        ticker: String,
    },
    TickerTypes,
    RelatedTickers {
        ticker: String,
    },
    BalanceSheets {
        ticker: String,
    },
    CashFlow {
        ticker: String,
    },
    Income {
        ticker: String,
    },
    Ratios {
        ticker: String,
    },
    Float {
        ticker: String,
    },
    ShortInterest {
        ticker: String,
    },
    ShortVolume {
        ticker: String,
    },
    SecEdgar {
        #[arg(long)]
        cik: Option<String>,
        #[arg(long, name = "form-type")]
        form_type: Option<String>,
        #[arg(long, name = "filing-date-gte")]
        filing_date_gte: Option<String>,
        #[arg(long, name = "filing-date-lte")]
        filing_date_lte: Option<String>,
    },
    TenK {
        ticker: String,
    },
    EightK {
        url: String,
    },
    Form3 {
        ticker: String,
    },
    Form4 {
        ticker: String,
    },
    ThirteenF {
        #[arg(long)]
        cik: Option<String>,
    },
    RiskFactors {
        ticker: String,
    },
    RiskCategories,
    News {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long, name = "published-utc-gte")]
        published_utc_gte: Option<String>,
        #[arg(long, name = "published-utc-lte")]
        published_utc_lte: Option<String>,
    },
    FullMarket {
        #[arg(long, name = "include-otc")]
        include_otc: Option<bool>,
    },
    Snapshot {
        ticker: String,
    },
    TopMovers {
        direction: String,
    },
    Unified {
        tickers: String,
    },
    Sma {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Ema {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Rsi {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Macd {
        ticker: String,
        timespan: String,
        series_type: String,
        from: String,
        to: String,
    },
    LastTrade {
        ticker: String,
    },
    LastQuote {
        ticker: String,
    },
    Trades {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Quotes {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
}

#[derive(Subcommand)]
pub enum OptionsCommands {
    Contract {
        options_ticker: String,
    },
    Aggregates {
        options_ticker: String,
        multiplier: u32,
        timespan: String,
        from: String,
        to: String,
    },
    Chain {
        underlying: String,
        #[arg(long, name = "strike-price")]
        strike_price: Option<f64>,
        #[arg(long, name = "strike-price-gte")]
        strike_price_gte: Option<f64>,
        #[arg(long, name = "strike-price-lte")]
        strike_price_lte: Option<f64>,
        #[arg(long, name = "expiration-date")]
        expiration_date: Option<String>,
        #[arg(long, name = "expiration-date-gte")]
        expiration_date_gte: Option<String>,
        #[arg(long, name = "expiration-date-lte")]
        expiration_date_lte: Option<String>,
        #[arg(long, name = "contract-type")]
        contract_type: Option<String>,
        #[arg(long)]
        order: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        sort: Option<String>,
    },
    AllContracts {
        #[arg(long, name = "underlying")]
        underlying: Option<String>,
        #[arg(long, name = "expiration-date")]
        expiration_date: Option<String>,
        #[arg(long, name = "contract-type")]
        contract_type: Option<String>,
    },
    Prev {
        options_ticker: String,
    },
    DailyTickerSummary {
        options_ticker: String,
        date: String,
    },
    Exchanges,
    MarketHolidays,
    MarketStatus,
    ConditionCodes,
    ContractSnapshot {
        underlying: String,
        options_ticker: String,
    },
    Unified {
        tickers: String,
    },
    Sma {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Ema {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Rsi {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Macd {
        ticker: String,
        timespan: String,
        series_type: String,
        from: String,
        to: String,
    },
    LastTrade {
        ticker: String,
    },
    Trades {
        options_ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Quotes {
        options_ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
}

#[derive(Subcommand)]
pub enum FuturesCommands {
    Aggregates {
        ticker: String,
        resolution: String,
        #[arg(long)]
        window_start: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Products {
        #[arg(long)]
        exchange: Option<String>,
    },
    Contracts {
        #[arg(long, name = "product-code")]
        product_code: Option<String>,
        #[arg(long)]
        active: Option<bool>,
    },
    Exchanges,
    MarketStatus {
        #[arg(long)]
        exchange: Option<String>,
    },
    Schedules {
        product_code: String,
    },
    ContractSnapshot {
        ticker: String,
    },
    Snapshots {
        #[arg(long, name = "product-code")]
        product_code: Option<String>,
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        sort: Option<String>,
    },
    Quotes {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Trades {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
}

#[derive(Subcommand)]
pub enum CryptoCommands {
    Ticker {
        symbol: String,
    },
    Aggregates {
        symbol: String,
        multiplier: u32,
        timespan: String,
        from: String,
        to: String,
    },
    AllTickers,
    Prev {
        symbol: String,
    },
    DailyMarketSummary {
        date: String,
    },
    DailyTickerSummary {
        symbol: String,
        date: String,
    },
    Exchanges,
    MarketHolidays,
    MarketStatus,
    ConditionCodes,
    FullMarket,
    Snapshot {
        ticker: String,
    },
    TopMovers {
        direction: String,
    },
    Unified {
        tickers: String,
    },
    Sma {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Ema {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Rsi {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Macd {
        ticker: String,
        timespan: String,
        series_type: String,
        from: String,
        to: String,
    },
    LastTrade {
        ticker: String,
    },
    LastQuote {
        ticker: String,
    },
    Trades {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
    Quotes {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
}

#[derive(Subcommand)]
pub enum ForexCommands {
    Aggregates {
        symbol: String,
        multiplier: u32,
        timespan: String,
        from: String,
        to: String,
    },
    Convert {
        from: String,
        to: String,
        #[arg(long)]
        amount: Option<f64>,
        #[arg(long)]
        precision: Option<u32>,
    },
    Prev {
        symbol: String,
    },
    DailyMarketSummary {
        date: String,
    },
    DailyTickerSummary {
        symbol: String,
        date: String,
    },
    Exchanges,
    MarketHolidays,
    MarketStatus,
    ConditionCodes,
    Ticker {
        symbol: String,
    },
    AllTickers,
    FullMarket,
    Snapshot {
        ticker: String,
    },
    TopMovers {
        direction: String,
    },
    Unified {
        tickers: String,
    },
    Sma {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Ema {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Rsi {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Macd {
        ticker: String,
        timespan: String,
        series_type: String,
        from: String,
        to: String,
    },
    LastQuote {
        ticker: String,
    },
    Quotes {
        ticker: String,
        #[arg(long, name = "timestamp-gte")]
        timestamp_gte: Option<String>,
        #[arg(long, name = "timestamp-lte")]
        timestamp_lte: Option<String>,
        #[arg(long)]
        limit: Option<u32>,
    },
}

#[derive(Subcommand)]
pub enum IndicesCommands {
    Ticker {
        symbol: String,
    },
    Aggregates {
        symbol: String,
        multiplier: u32,
        timespan: String,
        from: String,
        to: String,
    },
    AllTickers,
    Prev {
        symbol: String,
    },
    DailyTickerSummary {
        symbol: String,
        date: String,
    },
    MarketHolidays,
    MarketStatus,
    Snapshot {
        tickers: String,
    },
    Unified {
        tickers: String,
    },
    Sma {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Ema {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Rsi {
        ticker: String,
        timespan: String,
        window: u32,
        series_type: String,
        from: String,
        to: String,
    },
    Macd {
        ticker: String,
        timespan: String,
        series_type: String,
        from: String,
        to: String,
    },
}

#[derive(Subcommand)]
pub enum EconCommands {
    Inflation {
        #[arg(long)]
        limit: Option<u32>,
        #[arg(long)]
        sort: Option<String>,
    },
    InflationExpectations {
        #[arg(long)]
        limit: Option<u32>,
    },
    LaborMarket {
        #[arg(long)]
        limit: Option<u32>,
    },
    TreasuryYields {
        #[arg(long)]
        date: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum AltCommands {
    MerchantAggregates {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long)]
        sector: Option<String>,
        #[arg(long)]
        country: Option<String>,
        #[arg(long = "period-gte")]
        period_gte: Option<String>,
        #[arg(long = "period-lte")]
        period_lte: Option<String>,
    },
    MerchantHierarchy {
        #[arg(long)]
        sector: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum PartnersCliCommands {
    #[command(subcommand)]
    Benzinga(BenzingaCliCommands),
    #[command(subcommand)]
    Etf(EtfCliCommands),
    #[command(subcommand)]
    Tmx(TmxCliCommands),
}

#[derive(Subcommand)]
pub enum BenzingaCliCommands {
    AnalystDetails {
        #[arg(long, name = "analyst-id")]
        analyst_id: Option<String>,
        #[arg(long, name = "firm-id")]
        firm_id: Option<String>,
    },
    FirmDetails {
        #[arg(long, name = "firm-id")]
        firm_id: Option<String>,
    },
    AnalystInsights {
        #[arg(long)]
        ticker: Option<String>,
    },
    AnalystRatings {
        #[arg(long)]
        ticker: Option<String>,
    },
    BullsBearsSay {
        #[arg(long)]
        ticker: Option<String>,
    },
    ConsensusRatings {
        #[arg(long)]
        ticker: Option<String>,
    },
    CorporateGuidance {
        #[arg(long)]
        ticker: Option<String>,
    },
    Earnings {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long, name = "date-gte")]
        date_gte: Option<String>,
        #[arg(long, name = "date-lte")]
        date_lte: Option<String>,
    },
    News {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long, name = "published-gte")]
        published_gte: Option<String>,
        #[arg(long, name = "published-lte")]
        published_lte: Option<String>,
    },
}

#[derive(Subcommand)]
pub enum EtfCliCommands {
    Analytics {
        #[arg(long)]
        ticker: Option<String>,
    },
    Constituents {
        etf_ticker: String,
    },
    FundFlows {
        #[arg(long)]
        ticker: Option<String>,
    },
    Profiles {
        #[arg(long)]
        ticker: Option<String>,
    },
    Taxonomies,
}

#[derive(Subcommand)]
pub enum TmxCliCommands {
    CorporateEvents {
        #[arg(long)]
        ticker: Option<String>,
        #[arg(long, name = "event-type")]
        event_type: Option<String>,
        #[arg(long, name = "date-gte")]
        date_gte: Option<String>,
        #[arg(long, name = "date-lte")]
        date_lte: Option<String>,
    },
}
