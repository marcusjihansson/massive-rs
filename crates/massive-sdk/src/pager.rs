//! Generic `next_url` cursor pagination.
//!
//! The Massive API paginates long lists by including a `next_url` in each
//! page's response. A `Pager` walks the chain of pages for you, so client
//! methods can return a single `Vec<T>` instead of making you loop.
//!
//! To paginate a new endpoint, implement [`Paged`] for the response type
//! (next to the type in its model file) and then the endpoint's method
//! can call `Pager::<MyResponse>::new(...).collect()`.
//!
//! # Bounds
//!
//! [`Pager::collect`] is **unbounded**: it follows `next_url` until the
//! server stops returning one. If you want a hard cap on the number of
//! pages fetched (to bound memory/runtime on very large result sets), use
//! [`Pager::collect_max`] instead.

use crate::client::MassiveClient;
use crate::error::MassiveError;
use serde::de::DeserializeOwned;

/// A response that can be paged using the Massive `next_url` cursor.
///
/// Any list-style endpoint that returns `{ status, next_url, results }` can
/// implement this trait and be iterated via [`Pager`].
pub trait Paged {
    type Item;

    fn next_url(&self) -> Option<&str>;
    fn into_items(self) -> Vec<Self::Item>;
}

pub struct Pager<'a, P: Paged> {
    client: &'a MassiveClient,
    next: Option<String>,
    exhausted: bool,
    _phantom: std::marker::PhantomData<P>,
}

impl<'a, P: Paged + DeserializeOwned> Pager<'a, P> {
    pub fn new(client: &'a MassiveClient, first_url: impl Into<String>) -> Self {
        Self {
            client,
            next: Some(first_url.into()),
            exhausted: false,
            _phantom: std::marker::PhantomData,
        }
    }

    pub fn exhausted(&self) -> bool {
        self.exhausted
    }

    pub async fn next_page(&mut self) -> Result<Option<Vec<P::Item>>, MassiveError> {
        let Some(url) = self.next.take() else {
            return Ok(None);
        };

        let page: P = self.client.get_json(&url).await?;
        self.next = page.next_url().map(|s| s.to_string());

        if self.next.is_none() {
            self.exhausted = true;
        }

        Ok(Some(page.into_items()))
    }

    /// Collect **every** page by following `next_url` until exhausted.
    ///
    /// This is **unbounded**: a server that never stops returning a
    /// `next_url` will make this loop indefinitely (consuming memory the
    /// whole while). Prefer [`Pager::collect_max`] when you want a hard cap
    /// on the number of pages fetched.
    pub async fn collect(mut self) -> Result<Vec<P::Item>, MassiveError> {
        let mut all = Vec::new();
        while let Some(items) = self.next_page().await? {
            all.extend(items);
        }
        Ok(all)
    }

    /// Collect at most `max_pages` pages of results.
    ///
    /// Returns the accumulated items, which may be fewer than `max_pages`
    /// pages worth if pagination exhausts earlier. Use this to bound memory
    /// and runtime when walking very large result sets, or to sample the
    /// first few pages of a long stream.
    pub async fn collect_max(mut self, max_pages: usize) -> Result<Vec<P::Item>, MassiveError> {
        let mut all = Vec::new();
        for _ in 0..max_pages {
            match self.next_page().await? {
                Some(items) => all.extend(items),
                None => break,
            }
        }
        Ok(all)
    }
}
