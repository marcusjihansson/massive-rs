//! In-process tests for the TUI spec registry.
//!
//! Catches accidentally-removed specs, name collisions, and missing fields.
//! The runtime tests here complement the live-API integration tests in
//! `tests/integration_test.rs` — those exercise the SDK methods, these
//! exercise the spec definitions.

use super::build_registry;
use crate::tui::spec::AssetId;
use std::collections::{HashMap, HashSet};

/// Compile-time check that every `TuiSpec` in the registry typechecks.
/// This function is never called; if any spec body fails to compile
/// (wrong method, wrong args, wrong types), the function body fails
/// to compile and the build breaks. Pattern from problems_spec.md C6.
#[allow(dead_code)]
fn _assert_registry_typechecks() {
    let _: Vec<crate::tui::spec::TuiSpec> = build_registry();
}

#[test]
fn unique_name_per_asset() {
    let registry = build_registry();
    let mut seen: HashSet<(AssetId, &str)> = HashSet::new();
    for spec in &registry {
        let key = (spec.asset, spec.name);
        assert!(
            seen.insert(key),
            "duplicate name '{}' in asset {:?}",
            spec.name,
            spec.asset,
        );
    }
}

#[test]
fn every_asset_has_at_least_one_spec() {
    let registry = build_registry();
    let mut counts: HashMap<AssetId, usize> = HashMap::new();
    for spec in &registry {
        *counts.entry(spec.asset).or_insert(0) += 1;
    }
    for asset in AssetId::ALL {
        let count = counts.get(asset).copied().unwrap_or(0);
        assert!(
            count > 0,
            "no specs registered for asset {:?} (is a build() missing from build_registry()?)",
            asset,
        );
    }
}

#[test]
fn no_empty_spec_name() {
    for spec in &build_registry() {
        assert!(
            !spec.name.is_empty(),
            "spec in asset {:?} has empty name",
            spec.asset,
        );
        assert!(
            !spec.name.contains(' '),
            "spec name '{}' in asset {:?} contains a space",
            spec.name,
            spec.asset,
        );
    }
}

#[test]
fn no_empty_spec_description() {
    for spec in &build_registry() {
        assert!(
            !spec.description.is_empty(),
            "spec '{}' in asset {:?} has empty description",
            spec.name,
            spec.asset,
        );
    }
}
