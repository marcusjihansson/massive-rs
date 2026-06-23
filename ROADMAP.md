# Roadmap

This document tracks planned but not-yet-implemented capabilities. Items here
are intentionally out of scope for the current release and are tracked
separately so they don't block a future release.

## WebSocket streaming client (deferred)

**Status:** not yet implemented. The Massive API exposes a real-time
WebSocket streaming surface that this crate does **not** currently cover.
Only the REST API is implemented.

### Why it is deferred

The REST SDK is already a useful, reusable foundation on its own. A
WebSocket client is a substantial, self-contained piece of work (connection
lifecycle, reconnection, heartbeat, multiplexed subscriptions, back-pressure)
that deserves its own design pass and release rather than rushing it in
alongside the REST work. Deferring keeps the initial `0.1` release focused and
shippable.

### Planned design (subject to change)

Based on the architecture review, the intended shape is:

- **Single multiplexed connection** with typed `SubscriptionId` routing, plus a
  `tokio::sync::broadcast` / `mpsc` fan-out per subscription. Subscribing to
  dozens of tickers benefits from one connection and one decode loop.
- **Per-subscription `Receiver`s** so consumers get back-pressure and can drop
  individual streams independently.
- **Decoding** via `serde_json::from_slice` (avoid an intermediate `String`
  allocation) rather than zero-copy borrowing — financial payloads are large
  and borrow lifetimes complicate a multiplexed streaming architecture, so the
  complexity rarely pays off.
- **Connection lifecycle**: automatic reconnection with backoff and a
  heartbeat keep-alive; subscriptions re-established on reconnect.

### Tracking

This is tracked as a separate future plan. When implemented it will land in a
dedicated module (e.g. `massive_sdk::ws`) behind its own feature flag so REST
users pay no compile cost for it.
