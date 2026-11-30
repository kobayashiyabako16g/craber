//! CrabER's design tokens, and the generator that writes them into the web app.
//!
//! The web app's colours and sizes are stated once, in Rust, and written out to
//! `web/src/generated` so the stylesheet never states one of its own. They are
//! in a crate of their own rather than in `craber-core` because the two answer
//! to different things. `craber-core` is what a schema *is*, and is published
//! for others to build on; a hover colour is not part of that, and neither is a
//! program that emits CSS.
//!
//! What does stay in `craber-core` is the handful of node sizes in
//! [`craber_core::metrics`]: the layout reserves a box from them with no web
//! assets in reach, so they are facts about the diagram and not only about the
//! page. This crate reads them from there and adds the ones only the page
//! needs.
//!
//! Nothing depends on this crate. It is run, by `just bindings`.

// The generator, run by its own unit tests. See the module docs for why
// generating is a test at all.
#[cfg(test)]
mod codegen;
mod theme;

pub use theme::{Chrome, Theme};

/// Sizes only the web app reads, each with the custom property that carries
/// it. The ones the layout shares are [`craber_core::metrics::TOKENS`].
pub const WEB_METRICS: &[(&str, f32)] = &[
    ("--craber-sidebar-width", 230.0),
    // The node corner.
    ("--craber-radius", 8.0),
];
