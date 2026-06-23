//! The full TUI spec registry: 130 endpoints across 9 asset classes.

use crate::tui::spec::TuiSpec;

pub mod alternative;
pub mod crypto;
pub mod economy;
pub mod forex;
pub mod futures;
pub mod indices;
pub mod options;
pub mod partners;
pub mod stocks;

pub fn build_registry() -> Vec<TuiSpec> {
    let mut all = Vec::new();
    all.extend(stocks::build());
    all.extend(options::build());
    all.extend(futures::build());
    all.extend(crypto::build());
    all.extend(forex::build());
    all.extend(indices::build());
    all.extend(economy::build());
    all.extend(alternative::build());
    all.extend(partners::build());
    all
}

#[cfg(test)]
mod tests;
